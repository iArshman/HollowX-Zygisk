// SPDX-License-Identifier: GPL-3.0-or-later
// HollowX Clean-Room Pure-Zygisk BinderProxy Interceptor

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::{c_char, c_void};
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Mutex, OnceLock};

use jni::errors::ThrowRuntimeExAndDefault;
use jni::objects::{JObject, JString, JValue};
use jni::strings::JNIStr;
use jni::sys::{JNIEnv, JNINativeMethod, jboolean, jint, jobject};
use jni::{Env, EnvUnowned, jni_sig, jni_str};
use log::{debug, info};
use zygisk_api::api::{V4, ZygiskApi};

use crate::config::MergedAppConfig;

const TRANSACTION_INTERFACE: i32 = 1_598_968_902; // IBinder.INTERFACE_TRANSACTION
const TRANSACTION_PING: i32 = 1_599_098_439; // IBinder.PING_TRANSACTION
const TRANSACTION_DUMP: i32 = 1_598_246_212; // IBinder.DUMP_TRANSACTION
const FLAG_ONEWAY: i32 = 1;
const DEFAULT_CALL_TRANSACTION: i32 = 21; // IContentProvider.CALL_TRANSACTION fallback

const TRANSPORT_WIFI: i64 = 1;
const TRANSPORT_VPN: i32 = 4;
const NET_CAPABILITY_NOT_VPN: i32 = 15;
const TYPE_WIFI: i32 = 1;
const TYPE_VPN: i32 = 17;
const SIM_STATE_READY: i32 = 5;

#[derive(Clone, Debug)]
struct BinderConfig {
    hide_vpn: bool,
    hide_adb: bool,
    browser_spoof: bool,
    android_id: Option<String>,
    device_name: Option<String>,
    spoof_installer: Option<String>,
    carrier_alpha: Option<String>,
    carrier_plmn: Option<String>,
    carrier_iso: Option<String>,
    ram_gb: Option<u32>,
    location: Option<(f64, f64)>,
    locale_tag: Option<String>,
    wifi_mac: Option<String>,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
enum ServiceKind {
    ContentProvider,
    Connectivity,
    PackageManager,
    Telephony,
    Sub,
    Activity,
    Location,
    Locale,
    Wifi,
    Other,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum ContentCallKind {
    None,
    ZeroSetting,
    AndroidId,
    DeviceName,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum MethodAction {
    None,
    ContentCall,
    GetNetworkCapabilities,
    GetAllNetworkCapabilities,
    GetActiveNetworkInfo,
    GetAllNetworkInfo,
    GetInstallerPackageName,
    GetInstallSourceInfo,
    GetSimCountryIso,
    GetNetworkCountryIso,
    GetSimOperatorNumeric,
    GetNetworkOperator,
    GetSimOperatorName,
    GetNetworkOperatorName,
    GetSimState,
    GetActiveSubscriptionInfo,
    GetActiveSubscriptionInfoList,
    GetMemoryInfo,
    GetLastLocation,
    GetLocaleList,
    GetWifiConnectionInfo,
}

static BINDER_CFG: OnceLock<BinderConfig> = OnceLock::new();
static ORIG_TRANSACT_NATIVE: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static PROXY_CACHE: OnceLock<Mutex<HashMap<(i64, i32), ServiceKind>>> = OnceLock::new();
static TX_CACHE: OnceLock<Mutex<HashMap<(u8, i32), MethodAction>>> = OnceLock::new();
static CALL_TX_CODE: OnceLock<i32> = OnceLock::new();
static HAS_ATTRIBUTION_SOURCE: OnceLock<bool> = OnceLock::new();

thread_local! {
    static IN_HOOK: Cell<bool> = const { Cell::new(false) };
}

struct ReentrancyGuard;
impl ReentrancyGuard {
    fn enter() -> Option<Self> {
        if IN_HOOK.with(|c| c.get()) {
            return None;
        }
        IN_HOOK.with(|c| c.set(true));
        Some(Self)
    }
}
impl Drop for ReentrancyGuard {
    fn drop(&mut self) {
        IN_HOOK.with(|c| c.set(false));
    }
}

#[inline]
unsafe fn call_orig(
    raw_env: *mut JNIEnv,
    thiz: jobject,
    code: jint,
    data: jobject,
    reply: jobject,
    flags: jint,
) -> jboolean {
    let ptr = ORIG_TRANSACT_NATIVE.load(Ordering::Acquire);
    if ptr.is_null() {
        return false;
    }
    let orig: unsafe extern "C" fn(*mut JNIEnv, jobject, jint, jobject, jobject, jint) -> jboolean =
        unsafe { core::mem::transmute(ptr) };
    unsafe { orig(raw_env, thiz, code, data, reply, flags) }
}

unsafe extern "C" fn hooked_transact_native(
    raw_env: *mut JNIEnv,
    thiz: jobject,
    code: jint,
    data: jobject,
    reply: jobject,
    flags: jint,
) -> jboolean {
    if raw_env.is_null()
        || thiz.is_null()
        || data.is_null()
        || reply.is_null()
        || (flags & FLAG_ONEWAY) != 0
        || code == TRANSACTION_INTERFACE
        || code == TRANSACTION_PING
        || code == TRANSACTION_DUMP
    {
        return unsafe { call_orig(raw_env, thiz, code, data, reply, flags) };
    }

    let Some(_guard) = ReentrancyGuard::enter() else {
        return unsafe { call_orig(raw_env, thiz, code, data, reply, flags) };
    };

    let Some(cfg) = BINDER_CFG.get() else {
        return unsafe { call_orig(raw_env, thiz, code, data, reply, flags) };
    };

    let mut action = MethodAction::None;
    let mut content_call_kind = ContentCallKind::None;

    let mut unowned = unsafe { EnvUnowned::from_raw(raw_env) };
    unowned
        .with_env(|jenv| -> Result<(), jni::errors::Error> {
            let proxy = ManuallyDrop::new(unsafe { JObject::from_raw(jenv, thiz) });
            let service = classify_proxy(jenv, &proxy);
            if service == ServiceKind::Other {
                return Ok(());
            }
            let act = resolve_action(jenv, service, code, cfg);
            if act == MethodAction::None {
                return Ok(());
            }
            if act == MethodAction::ContentCall {
                let data_obj = ManuallyDrop::new(unsafe { JObject::from_raw(jenv, data) });
                content_call_kind = classify_settings_call(jenv, &data_obj, cfg);
                if content_call_kind == ContentCallKind::None {
                    return Ok(());
                }
            }
            action = act;
            Ok(())
        })
        .resolve::<ThrowRuntimeExAndDefault>();

    let orig_ret = unsafe { call_orig(raw_env, thiz, code, data, reply, flags) };
    if !orig_ret || action == MethodAction::None {
        return orig_ret;
    }

    let mut unowned_post = unsafe { EnvUnowned::from_raw(raw_env) };
    unowned_post
        .with_env(|jenv| -> Result<(), jni::errors::Error> {
            let reply_obj = ManuallyDrop::new(unsafe { JObject::from_raw(jenv, reply) });
            match action {
                MethodAction::ContentCall => match content_call_kind {
                    ContentCallKind::ZeroSetting => {
                        patch_settings_bundle_reply(jenv, &reply_obj, "0");
                    }
                    ContentCallKind::AndroidId => {
                        if let Some(ref aid) = cfg.android_id {
                            patch_settings_bundle_reply(jenv, &reply_obj, aid);
                        }
                    }
                    ContentCallKind::DeviceName => {
                        if let Some(ref name) = cfg.device_name {
                            patch_settings_bundle_reply(jenv, &reply_obj, name);
                        }
                    }
                    ContentCallKind::None => {}
                },
                MethodAction::GetNetworkCapabilities => {
                    patch_network_capabilities_reply(jenv, &reply_obj);
                }
                MethodAction::GetAllNetworkCapabilities => {
                    patch_all_network_capabilities_reply(jenv, &reply_obj);
                }
                MethodAction::GetActiveNetworkInfo => {
                    patch_network_info_reply(jenv, &reply_obj);
                }
                MethodAction::GetAllNetworkInfo => {
                    patch_all_network_info_reply(jenv, &reply_obj);
                }
                MethodAction::GetInstallerPackageName => {
                    if let Some(ref installer) = cfg.spoof_installer {
                        rewrite_string_reply(jenv, &reply_obj, installer);
                    }
                }
                MethodAction::GetInstallSourceInfo => {
                    if let Some(ref installer) = cfg.spoof_installer {
                        patch_install_source_info_reply(jenv, &reply_obj, installer);
                    }
                }
                MethodAction::GetSimCountryIso | MethodAction::GetNetworkCountryIso => {
                    if let Some(ref iso) = cfg.carrier_iso {
                        rewrite_string_reply(jenv, &reply_obj, iso);
                    }
                }
                MethodAction::GetSimOperatorNumeric | MethodAction::GetNetworkOperator => {
                    if let Some(ref plmn) = cfg.carrier_plmn {
                        rewrite_string_reply(jenv, &reply_obj, plmn);
                    }
                }
                MethodAction::GetSimOperatorName | MethodAction::GetNetworkOperatorName => {
                    if let Some(ref alpha) = cfg.carrier_alpha {
                        rewrite_string_reply(jenv, &reply_obj, alpha);
                    }
                }
                MethodAction::GetSimState => {
                    rewrite_int_reply(jenv, &reply_obj, SIM_STATE_READY);
                }
                MethodAction::GetActiveSubscriptionInfo => {
                    patch_subscription_info_reply(jenv, &reply_obj, cfg);
                }
                MethodAction::GetActiveSubscriptionInfoList => {
                    patch_subscription_list_reply(jenv, &reply_obj, cfg);
                }
                MethodAction::GetMemoryInfo => {
                    if let Some(ram_gb) = cfg.ram_gb {
                        patch_memory_info_reply(jenv, &reply_obj, ram_gb);
                    }
                }
                MethodAction::GetLastLocation => {
                    if let Some((lat, lon)) = cfg.location {
                        patch_location_reply(jenv, &reply_obj, lat, lon);
                    }
                }
                MethodAction::GetLocaleList => {
                    if let Some(ref tag) = cfg.locale_tag {
                        patch_locale_list_reply(jenv, &reply_obj, tag);
                    }
                }
                MethodAction::GetWifiConnectionInfo => {
                    if let Some(ref mac) = cfg.wifi_mac {
                        patch_wifi_info_reply(jenv, &reply_obj, mac);
                    }
                }
                MethodAction::None => {}
            }
            Ok(())
        })
        .resolve::<ThrowRuntimeExAndDefault>();

    orig_ret
}

fn proxy_cache_key(jenv: &mut Env, proxy: &JObject) -> Option<(i64, i32)> {
    // Pair the unique native C++ BinderProxy pointer (`mNativeData` on API 28+, `mObject` on older)
    // with Java `identityHashCode` so live proxies never collide and GC-reused native pointers
    // do not serve stale service classifications.
    let native_ptr = jenv
        .get_field(proxy, jni_str!("mNativeData"), jni_sig!("J"))
        .and_then(|v| v.j())
        .or_else(|_| {
            jenv.exception_clear();
            jenv.get_field(proxy, jni_str!("mObject"), jni_sig!("J"))
                .and_then(|v| v.j())
        })
        .ok()?;
    jenv.exception_clear();
    if native_ptr == 0 {
        return None;
    }

    let sys_cls = match jenv.find_class(jni_str!("java/lang/System")) {
        Ok(c) => c,
        Err(_) => {
            jenv.exception_clear();
            return None;
        }
    };
    let hash = match jenv
        .call_static_method(
            &sys_cls,
            jni_str!("identityHashCode"),
            jni_sig!("(Ljava/lang/Object;)I"),
            &[JValue::Object(proxy)],
        )
        .and_then(|v| v.i())
    {
        Ok(h) => h,
        Err(_) => {
            jenv.exception_clear();
            return None;
        }
    };

    Some((native_ptr, hash))
}

fn classify_proxy(jenv: &mut Env, proxy: &JObject) -> ServiceKind {
    let cache_key = proxy_cache_key(jenv, proxy);
    let cache = PROXY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(key) = cache_key
        && let Ok(guard) = cache.lock()
        && let Some(kind) = guard.get(&key)
    {
        return *kind;
    }

    let desc = match jenv
        .call_method(
            proxy,
            jni_str!("getInterfaceDescriptor"),
            jni_sig!("()Ljava/lang/String;"),
            &[],
        )
        .and_then(|v| v.l())
    {
        Ok(obj) if !obj.is_null() => {
            let jstr = unsafe { JString::from_raw(jenv, obj.into_raw()) };
            jstr.try_to_string(jenv).unwrap_or_default()
        }
        _ => {
            jenv.exception_clear();
            return ServiceKind::Other;
        }
    };

    let kind = match desc.as_str() {
        "android.content.IContentProvider" => ServiceKind::ContentProvider,
        "android.net.IConnectivityManager" => ServiceKind::Connectivity,
        "android.content.pm.IPackageManager" => ServiceKind::PackageManager,
        "com.android.internal.telephony.ITelephony" => ServiceKind::Telephony,
        "com.android.internal.telephony.ISub" => ServiceKind::Sub,
        "android.app.IActivityManager" => ServiceKind::Activity,
        "android.location.ILocationManager" => ServiceKind::Location,
        "android.app.ILocaleManager" => ServiceKind::Locale,
        "android.net.wifi.IWifiManager" => ServiceKind::Wifi,
        _ => ServiceKind::Other,
    };

    if let Some(key) = cache_key
        && let Ok(mut guard) = cache.lock()
    {
        if guard.len() > 512 {
            guard.clear();
        }
        guard.insert(key, kind);
    }

    kind
}

fn resolve_call_tx_code(jenv: &mut Env) -> i32 {
    *CALL_TX_CODE.get_or_init(|| {
        if let Ok(cls) = jenv.find_class(jni_str!("android/content/IContentProvider"))
            && let Ok(val) = jenv
                .get_static_field(&cls, jni_str!("CALL_TRANSACTION"), jni_sig!("I"))
                .and_then(|v| v.i())
        {
            return val;
        }
        jenv.exception_clear();
        DEFAULT_CALL_TRANSACTION
    })
}

fn fallback_tx_name(
    jenv: &mut Env,
    stub_cls: &jni::objects::JClass,
    service: ServiceKind,
    code: i32,
) -> Option<&'static str> {
    let candidates: &[(&JNIStr, &'static str)] = match service {
        ServiceKind::Connectivity => &[
            (
                jni_str!("TRANSACTION_getNetworkCapabilities"),
                "getNetworkCapabilities",
            ),
            (
                jni_str!("TRANSACTION_getAllNetworkCapabilities"),
                "getAllNetworkCapabilities",
            ),
            (
                jni_str!("TRANSACTION_getActiveNetworkInfo"),
                "getActiveNetworkInfo",
            ),
            (jni_str!("TRANSACTION_getNetworkInfo"), "getNetworkInfo"),
            (
                jni_str!("TRANSACTION_getNetworkInfoForType"),
                "getNetworkInfoForType",
            ),
            (
                jni_str!("TRANSACTION_getAllNetworkInfo"),
                "getAllNetworkInfo",
            ),
        ],
        ServiceKind::PackageManager => &[
            (
                jni_str!("TRANSACTION_getInstallerPackageName"),
                "getInstallerPackageName",
            ),
            (
                jni_str!("TRANSACTION_getInstallSourceInfo"),
                "getInstallSourceInfo",
            ),
        ],
        ServiceKind::Telephony => &[
            (jni_str!("TRANSACTION_getSimCountryIso"), "getSimCountryIso"),
            (
                jni_str!("TRANSACTION_getSimCountryIsoForPhone"),
                "getSimCountryIsoForPhone",
            ),
            (
                jni_str!("TRANSACTION_getSimCountryIsoForSubscriber"),
                "getSimCountryIsoForSubscriber",
            ),
            (
                jni_str!("TRANSACTION_getNetworkCountryIso"),
                "getNetworkCountryIso",
            ),
            (
                jni_str!("TRANSACTION_getNetworkCountryIsoForPhone"),
                "getNetworkCountryIsoForPhone",
            ),
            (
                jni_str!("TRANSACTION_getNetworkCountryIsoForSubscription"),
                "getNetworkCountryIsoForSubscription",
            ),
            (
                jni_str!("TRANSACTION_getSimOperatorNumeric"),
                "getSimOperatorNumeric",
            ),
            (
                jni_str!("TRANSACTION_getSimOperatorNumericForPhone"),
                "getSimOperatorNumericForPhone",
            ),
            (
                jni_str!("TRANSACTION_getSimOperatorNumericForSubscription"),
                "getSimOperatorNumericForSubscription",
            ),
            (
                jni_str!("TRANSACTION_getNetworkOperator"),
                "getNetworkOperator",
            ),
            (
                jni_str!("TRANSACTION_getNetworkOperatorForPhone"),
                "getNetworkOperatorForPhone",
            ),
            (
                jni_str!("TRANSACTION_getNetworkOperatorForSubscription"),
                "getNetworkOperatorForSubscription",
            ),
            (
                jni_str!("TRANSACTION_getSimOperatorName"),
                "getSimOperatorName",
            ),
            (
                jni_str!("TRANSACTION_getSimOperatorNameForPhone"),
                "getSimOperatorNameForPhone",
            ),
            (
                jni_str!("TRANSACTION_getSimOperatorNameForSubscription"),
                "getSimOperatorNameForSubscription",
            ),
            (
                jni_str!("TRANSACTION_getNetworkOperatorName"),
                "getNetworkOperatorName",
            ),
            (
                jni_str!("TRANSACTION_getNetworkOperatorNameForPhone"),
                "getNetworkOperatorNameForPhone",
            ),
            (
                jni_str!("TRANSACTION_getNetworkOperatorNameForSubscription"),
                "getNetworkOperatorNameForSubscription",
            ),
            (jni_str!("TRANSACTION_getSimState"), "getSimState"),
            (
                jni_str!("TRANSACTION_getSimStateForSlotIndex"),
                "getSimStateForSlotIndex",
            ),
        ],
        ServiceKind::Sub => &[
            (
                jni_str!("TRANSACTION_getActiveSubscriptionInfoList"),
                "getActiveSubscriptionInfoList",
            ),
            (
                jni_str!("TRANSACTION_getAllSubscriptionInfoList"),
                "getAllSubscriptionInfoList",
            ),
            (
                jni_str!("TRANSACTION_getActiveSubscriptionInfo"),
                "getActiveSubscriptionInfo",
            ),
            (
                jni_str!("TRANSACTION_getActiveSubscriptionInfoForSimSlotIndex"),
                "getActiveSubscriptionInfoForSimSlotIndex",
            ),
        ],
        ServiceKind::Activity => &[(jni_str!("TRANSACTION_getMemoryInfo"), "getMemoryInfo")],
        ServiceKind::Location => &[(jni_str!("TRANSACTION_getLastLocation"), "getLastLocation")],
        ServiceKind::Locale => &[(jni_str!("TRANSACTION_getSystemLocales"), "getSystemLocales")],
        ServiceKind::Wifi => &[(
            jni_str!("TRANSACTION_getConnectionInfo"),
            "getConnectionInfo",
        )],
        _ => &[],
    };

    for (field, name) in candidates {
        if let Ok(val) = jenv
            .get_static_field(stub_cls, *field, jni_sig!("I"))
            .and_then(|v| v.i())
            && val == code
        {
            return Some(*name);
        }
        jenv.exception_clear();
    }
    None
}

fn resolve_action(
    jenv: &mut Env,
    service: ServiceKind,
    code: i32,
    cfg: &BinderConfig,
) -> MethodAction {
    if service == ServiceKind::ContentProvider {
        if !cfg.hide_adb && cfg.android_id.is_none() && cfg.device_name.is_none() {
            return MethodAction::None;
        }
        return if code == resolve_call_tx_code(jenv) {
            MethodAction::ContentCall
        } else {
            MethodAction::None
        };
    }

    let has_carrier =
        cfg.carrier_alpha.is_some() || cfg.carrier_plmn.is_some() || cfg.carrier_iso.is_some();

    let service_key = match service {
        ServiceKind::Connectivity => {
            if !cfg.hide_vpn {
                return MethodAction::None;
            }
            1u8
        }
        ServiceKind::PackageManager => {
            if cfg.spoof_installer.is_none() {
                return MethodAction::None;
            }
            2u8
        }
        ServiceKind::Telephony => {
            if !has_carrier {
                return MethodAction::None;
            }
            3u8
        }
        ServiceKind::Sub => {
            if !has_carrier {
                return MethodAction::None;
            }
            4u8
        }
        ServiceKind::Activity => {
            if cfg.ram_gb.is_none() {
                return MethodAction::None;
            }
            5u8
        }
        ServiceKind::Location => {
            if cfg.location.is_none() {
                return MethodAction::None;
            }
            6u8
        }
        ServiceKind::Locale => {
            if cfg.locale_tag.is_none() {
                return MethodAction::None;
            }
            7u8
        }
        ServiceKind::Wifi => {
            if cfg.wifi_mac.is_none() {
                return MethodAction::None;
            }
            8u8
        }
        _ => return MethodAction::None,
    };

    let tx_cache = TX_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = tx_cache.lock()
        && let Some(act) = guard.get(&(service_key, code))
    {
        return *act;
    }

    let stub_name = match service {
        ServiceKind::Connectivity => jni_str!("android/net/IConnectivityManager$Stub"),
        ServiceKind::PackageManager => jni_str!("android/content/pm/IPackageManager$Stub"),
        ServiceKind::Telephony => jni_str!("com/android/internal/telephony/ITelephony$Stub"),
        ServiceKind::Sub => jni_str!("com/android/internal/telephony/ISub$Stub"),
        ServiceKind::Activity => jni_str!("android/app/IActivityManager$Stub"),
        ServiceKind::Location => jni_str!("android/location/ILocationManager$Stub"),
        ServiceKind::Locale => jni_str!("android/app/ILocaleManager$Stub"),
        ServiceKind::Wifi => jni_str!("android/net/wifi/IWifiManager$Stub"),
        _ => return MethodAction::None,
    };

    let mut method_name = String::new();
    if let Ok(stub_cls) = jenv.find_class(stub_name) {
        if let Ok(obj) = jenv
            .call_static_method(
                &stub_cls,
                jni_str!("getDefaultTransactionName"),
                jni_sig!("(I)Ljava/lang/String;"),
                &[JValue::Int(code)],
            )
            .and_then(|v| v.l())
            && !obj.is_null()
        {
            let jstr = unsafe { JString::from_raw(jenv, obj.into_raw()) };
            method_name = jstr.try_to_string(jenv).unwrap_or_default();
        } else {
            jenv.exception_clear();
        }
        if method_name.is_empty()
            && let Some(fb) = fallback_tx_name(jenv, &stub_cls, service, code)
        {
            method_name = fb.to_string();
        }
    } else {
        jenv.exception_clear();
    }

    let action = match (service, method_name.as_str()) {
        (ServiceKind::Connectivity, "getNetworkCapabilities") => {
            MethodAction::GetNetworkCapabilities
        }
        (ServiceKind::Connectivity, "getAllNetworkCapabilities") => {
            MethodAction::GetAllNetworkCapabilities
        }
        (
            ServiceKind::Connectivity,
            "getActiveNetworkInfo" | "getNetworkInfo" | "getNetworkInfoForType",
        ) => MethodAction::GetActiveNetworkInfo,
        (ServiceKind::Connectivity, "getAllNetworkInfo") => MethodAction::GetAllNetworkInfo,
        (ServiceKind::PackageManager, "getInstallerPackageName") => {
            MethodAction::GetInstallerPackageName
        }
        (ServiceKind::PackageManager, "getInstallSourceInfo") => MethodAction::GetInstallSourceInfo,
        (
            ServiceKind::Telephony,
            "getSimCountryIso" | "getSimCountryIsoForPhone" | "getSimCountryIsoForSubscriber",
        ) => MethodAction::GetSimCountryIso,
        (
            ServiceKind::Telephony,
            "getNetworkCountryIso"
            | "getNetworkCountryIsoForPhone"
            | "getNetworkCountryIsoForSubscription",
        ) => MethodAction::GetNetworkCountryIso,
        (
            ServiceKind::Telephony,
            "getSimOperatorNumeric"
            | "getSimOperatorNumericForPhone"
            | "getSimOperatorNumericForSubscription",
        ) => MethodAction::GetSimOperatorNumeric,
        (
            ServiceKind::Telephony,
            "getNetworkOperator"
            | "getNetworkOperatorForPhone"
            | "getNetworkOperatorForSubscription",
        ) => MethodAction::GetNetworkOperator,
        (
            ServiceKind::Telephony,
            "getSimOperatorName"
            | "getSimOperatorNameForPhone"
            | "getSimOperatorNameForSubscription",
        ) => MethodAction::GetSimOperatorName,
        (
            ServiceKind::Telephony,
            "getNetworkOperatorName"
            | "getNetworkOperatorNameForPhone"
            | "getNetworkOperatorNameForSubscription",
        ) => MethodAction::GetNetworkOperatorName,
        (ServiceKind::Telephony, "getSimState" | "getSimStateForSlotIndex") => {
            MethodAction::GetSimState
        }
        (
            ServiceKind::Sub,
            "getActiveSubscriptionInfo" | "getActiveSubscriptionInfoForSimSlotIndex",
        ) => MethodAction::GetActiveSubscriptionInfo,
        (ServiceKind::Sub, "getActiveSubscriptionInfoList" | "getAllSubscriptionInfoList") => {
            MethodAction::GetActiveSubscriptionInfoList
        }
        (ServiceKind::Activity, "getMemoryInfo") => MethodAction::GetMemoryInfo,
        (ServiceKind::Location, "getLastLocation") => MethodAction::GetLastLocation,
        (ServiceKind::Locale, "getSystemLocales") => MethodAction::GetLocaleList,
        (ServiceKind::Wifi, "getConnectionInfo") => MethodAction::GetWifiConnectionInfo,
        _ => MethodAction::None,
    };

    if let Ok(mut guard) = tx_cache.lock() {
        guard.insert((service_key, code), action);
    }

    action
}

fn has_attribution_source_class(jenv: &mut Env) -> bool {
    *HAS_ATTRIBUTION_SOURCE.get_or_init(|| {
        let ok = jenv
            .find_class(jni_str!("android/content/AttributionSource"))
            .is_ok();
        jenv.exception_clear();
        ok
    })
}

fn read_parcel_string(jenv: &mut Env, parcel: &JObject) -> Option<String> {
    let obj = match jenv
        .call_method(
            parcel,
            jni_str!("readString"),
            jni_sig!("()Ljava/lang/String;"),
            &[],
        )
        .and_then(|v| v.l())
    {
        Ok(o) => o,
        Err(_) => {
            jenv.exception_clear();
            return None;
        }
    };
    if obj.is_null() {
        return Some(String::new());
    }
    let jstr = unsafe { JString::from_raw(jenv, obj.into_raw()) };
    Some(jstr.try_to_string(jenv).unwrap_or_default())
}

fn match_settings_method_arg(method: &str, arg: &str, cfg: &BinderConfig) -> ContentCallKind {
    if method == "GET_global" {
        if cfg.hide_adb
            && matches!(
                arg,
                "adb_enabled" | "adb_wifi_enabled" | "development_settings_enabled"
            )
        {
            return ContentCallKind::ZeroSetting;
        }
        if cfg.device_name.is_some()
            && matches!(
                arg,
                "device_name" | "unified_device_name" | "wifi_p2p_device_name"
            )
        {
            return ContentCallKind::DeviceName;
        }
    } else if method == "GET_secure" {
        if cfg.hide_adb && matches!(arg, "adb_enabled" | "development_settings_enabled") {
            return ContentCallKind::ZeroSetting;
        }
        if cfg.android_id.is_some() && arg == "android_id" {
            return ContentCallKind::AndroidId;
        }
        if cfg.device_name.is_some() && matches!(arg, "bluetooth_name" | "device_name") {
            return ContentCallKind::DeviceName;
        }
    } else if method == "GET_system"
        && cfg.device_name.is_some()
        && matches!(arg, "bluetooth_name" | "device_name" | "lg_device_name")
    {
        return ContentCallKind::DeviceName;
    }
    ContentCallKind::None
}

/// Non-destructively parses `IContentProvider.call` request `Parcel` across Android 10–16
/// without calling `Parcel.marshall()` (which throws on Android 12+ because `AttributionSource`
/// carries a live `IBinder` token).
fn classify_settings_call(
    jenv: &mut Env,
    data_obj: &JObject,
    cfg: &BinderConfig,
) -> ContentCallKind {
    let orig_pos = match jenv
        .call_method(data_obj, jni_str!("dataPosition"), jni_sig!("()I"), &[])
        .and_then(|v| v.i())
    {
        Ok(pos) => pos,
        Err(_) => {
            jenv.exception_clear();
            return ContentCallKind::None;
        }
    };

    let restore_pos = |jenv: &mut Env| {
        jenv.exception_clear();
        let _ = jenv.call_method(
            data_obj,
            jni_str!("setDataPosition"),
            jni_sig!("(I)V"),
            &[JValue::Int(orig_pos)],
        );
        jenv.exception_clear();
    };

    let _ = jenv.call_method(
        data_obj,
        jni_str!("setDataPosition"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    jenv.exception_clear();

    let Ok(iface_str) = jenv.new_string("android.content.IContentProvider") else {
        restore_pos(jenv);
        return ContentCallKind::None;
    };
    if jenv
        .call_method(
            data_obj,
            jni_str!("enforceInterface"),
            jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&iface_str)],
        )
        .is_err()
    {
        restore_pos(jenv);
        return ContentCallKind::None;
    }

    let after_iface_pos = jenv
        .call_method(data_obj, jni_str!("dataPosition"), jni_sig!("()I"), &[])
        .and_then(|v| v.i())
        .unwrap_or(0);
    jenv.exception_clear();

    let mut result = ContentCallKind::None;

    if has_attribution_source_class(jenv) {
        // Android 12–16 (API 31+): AttributionSource followed by (authority, method, arg, extras)
        if let Ok(attr_cls) = jenv.find_class(jni_str!("android/content/AttributionSource"))
            && let Ok(creator_obj) = jenv
                .get_static_field(
                    &attr_cls,
                    jni_str!("CREATOR"),
                    jni_sig!("Landroid/os/Parcelable$Creator;"),
                )
                .and_then(|v| v.l())
        {
            // Standard AOSP ContentProviderProxy.call writes AttributionSource directly without a presence int.
            if jenv
                .call_method(
                    &creator_obj,
                    jni_str!("createFromParcel"),
                    jni_sig!("(Landroid/os/Parcel;)Ljava/lang/Object;"),
                    &[JValue::Object(data_obj)],
                )
                .is_ok()
            {
                if let (Some(authority), Some(method), Some(arg)) = (
                    read_parcel_string(jenv, data_obj),
                    read_parcel_string(jenv, data_obj),
                    read_parcel_string(jenv, data_obj),
                ) && authority == "settings"
                {
                    result = match_settings_method_arg(&method, &arg, cfg);
                }
            } else {
                jenv.exception_clear();
            }

            // Fallback in case a ROM serialized AttributionSource with a leading nullability int (writeTypedObject).
            if result == ContentCallKind::None {
                let _ = jenv.call_method(
                    data_obj,
                    jni_str!("setDataPosition"),
                    jni_sig!("(I)V"),
                    &[JValue::Int(after_iface_pos)],
                );
                jenv.exception_clear();
                if jenv
                    .call_method(
                        data_obj,
                        jni_str!("readTypedObject"),
                        jni_sig!("(Landroid/os/Parcelable$Creator;)Ljava/lang/Object;"),
                        &[JValue::Object(&creator_obj)],
                    )
                    .is_ok()
                {
                    if let (Some(authority), Some(method), Some(arg)) = (
                        read_parcel_string(jenv, data_obj),
                        read_parcel_string(jenv, data_obj),
                        read_parcel_string(jenv, data_obj),
                    ) && authority == "settings"
                    {
                        result = match_settings_method_arg(&method, &arg, cfg);
                    }
                } else {
                    jenv.exception_clear();
                }
            }
        } else {
            jenv.exception_clear();
        }
    } else {
        // Android 10 (API 29): callingPkg, authority, method, arg
        // Android 11 (API 30): callingPkg, attributionTag, authority, method, arg
        let _calling_pkg = read_parcel_string(jenv, data_obj);
        if let Some(s1) = read_parcel_string(jenv, data_obj) {
            if s1 == "settings" {
                if let (Some(method), Some(arg)) = (
                    read_parcel_string(jenv, data_obj),
                    read_parcel_string(jenv, data_obj),
                ) {
                    result = match_settings_method_arg(&method, &arg, cfg);
                }
            } else if let Some(s2) = read_parcel_string(jenv, data_obj)
                && s2 == "settings"
                && let (Some(method), Some(arg)) = (
                    read_parcel_string(jenv, data_obj),
                    read_parcel_string(jenv, data_obj),
                )
            {
                result = match_settings_method_arg(&method, &arg, cfg);
            }
        }
    }

    restore_pos(jenv);
    result
}

fn reset_reply_cursor(jenv: &mut Env, reply: &JObject) {
    let _ = jenv.call_method(
        reply,
        jni_str!("setDataPosition"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    jenv.exception_clear();
}

fn patch_settings_bundle_reply(jenv: &mut Env, reply: &JObject, new_val: &str) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }

    let Ok(bundle_obj) = jenv
        .call_method(
            reply,
            jni_str!("readBundle"),
            jni_sig!("()Landroid/os/Bundle;"),
            &[],
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };

    if bundle_obj.is_null() {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let Ok(k) = jenv.new_string("value") else {
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(v) = jenv.new_string(new_val) else {
        reset_reply_cursor(jenv, reply);
        return;
    };
    if jenv
        .call_method(
            &bundle_obj,
            jni_str!("putString"),
            jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
            &[JValue::Object(&k), JValue::Object(&v)],
        )
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }

    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeBundle"),
        jni_sig!("(Landroid/os/Bundle;)V"),
        &[JValue::Object(&bundle_obj)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn scrub_network_capabilities(jenv: &mut Env, caps_obj: &JObject) -> bool {
    if caps_obj.is_null() {
        return false;
    }
    let has_vpn = jenv
        .call_method(
            caps_obj,
            jni_str!("hasTransport"),
            jni_sig!("(I)Z"),
            &[JValue::Int(TRANSPORT_VPN)],
        )
        .and_then(|v| v.z())
        .unwrap_or(false);
    if !has_vpn {
        return false;
    }

    let Ok(mut transports) = jenv
        .get_field(caps_obj, jni_str!("mTransportTypes"), jni_sig!("J"))
        .and_then(|v| v.j())
    else {
        jenv.exception_clear();
        return false;
    };
    transports &= !(1i64 << TRANSPORT_VPN);
    if transports == 0 {
        transports = 1i64 << TRANSPORT_WIFI;
    }
    if jenv
        .set_field(
            caps_obj,
            jni_str!("mTransportTypes"),
            jni_sig!("J"),
            JValue::Long(transports),
        )
        .is_err()
    {
        jenv.exception_clear();
        return false;
    }

    if let Ok(caps_mask) = jenv
        .get_field(caps_obj, jni_str!("mCapabilities"), jni_sig!("J"))
        .and_then(|v| v.j())
    {
        let new_mask = caps_mask | (1i64 << NET_CAPABILITY_NOT_VPN);
        let _ = jenv.set_field(
            caps_obj,
            jni_str!("mCapabilities"),
            jni_sig!("J"),
            JValue::Long(new_mask),
        );
    }
    jenv.exception_clear();
    true
}

fn patch_network_capabilities_reply(jenv: &mut Env, reply: &JObject) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }

    let Ok(present) = jenv
        .call_method(reply, jni_str!("readInt"), jni_sig!("()I"), &[])
        .and_then(|v| v.i())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if present == 0 {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let Ok(nc_cls) = jenv.find_class(jni_str!("android/net/NetworkCapabilities")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(creator_obj) = jenv
        .get_static_field(
            &nc_cls,
            jni_str!("CREATOR"),
            jni_sig!("Landroid/os/Parcelable$Creator;"),
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(caps_obj) = jenv
        .call_method(
            &creator_obj,
            jni_str!("createFromParcel"),
            jni_sig!("(Landroid/os/Parcel;)Ljava/lang/Object;"),
            &[JValue::Object(reply)],
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };

    if !scrub_network_capabilities(jenv, &caps_obj) {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeInt"),
        jni_sig!("(I)V"),
        &[JValue::Int(1)],
    );
    let _ = jenv.call_method(
        &caps_obj,
        jni_str!("writeToParcel"),
        jni_sig!("(Landroid/os/Parcel;I)V"),
        &[JValue::Object(reply), JValue::Int(0)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn patch_all_network_capabilities_reply(jenv: &mut Env, reply: &JObject) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }

    let Ok(nc_cls) = jenv.find_class(jni_str!("android/net/NetworkCapabilities")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(creator_obj) = jenv
        .get_static_field(
            &nc_cls,
            jni_str!("CREATOR"),
            jni_sig!("Landroid/os/Parcelable$Creator;"),
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(arr_obj) = jenv
        .call_method(
            reply,
            jni_str!("createTypedArray"),
            jni_sig!("(Landroid/os/Parcelable$Creator;)[Ljava/lang/Object;"),
            &[JValue::Object(&creator_obj)],
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if arr_obj.is_null() {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let Ok(refl_cls) = jenv.find_class(jni_str!("java/lang/reflect/Array")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let len = jenv
        .call_static_method(
            &refl_cls,
            jni_str!("getLength"),
            jni_sig!("(Ljava/lang/Object;)I"),
            &[JValue::Object(&arr_obj)],
        )
        .and_then(|v| v.i())
        .unwrap_or(0);

    let mut changed = false;
    for i in 0..len {
        if let Ok(item) = jenv
            .call_static_method(
                &refl_cls,
                jni_str!("get"),
                jni_sig!("(Ljava/lang/Object;I)Ljava/lang/Object;"),
                &[JValue::Object(&arr_obj), JValue::Int(i)],
            )
            .and_then(|v| v.l())
            && scrub_network_capabilities(jenv, &item)
        {
            changed = true;
        }
        jenv.exception_clear();
    }

    if !changed {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeTypedArray"),
        jni_sig!("([Landroid/os/Parcelable;I)V"),
        &[JValue::Object(&arr_obj), JValue::Int(0)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn scrub_network_info(jenv: &mut Env, info_obj: &JObject) -> bool {
    if info_obj.is_null() {
        return false;
    }
    let net_type = jenv
        .call_method(info_obj, jni_str!("getType"), jni_sig!("()I"), &[])
        .and_then(|v| v.i())
        .unwrap_or(-1);
    if net_type != TYPE_VPN {
        jenv.exception_clear();
        return false;
    }
    let _ = jenv.set_field(
        info_obj,
        jni_str!("mNetworkType"),
        jni_sig!("I"),
        JValue::Int(TYPE_WIFI),
    );
    jenv.exception_clear();
    if let Ok(wifi_str) = jenv.new_string("WIFI") {
        let _ = jenv.set_field(
            info_obj,
            jni_str!("mTypeName"),
            jni_sig!("Ljava/lang/String;"),
            JValue::Object(&wifi_str),
        );
    }
    jenv.exception_clear();
    true
}

fn patch_network_info_reply(jenv: &mut Env, reply: &JObject) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(present) = jenv
        .call_method(reply, jni_str!("readInt"), jni_sig!("()I"), &[])
        .and_then(|v| v.i())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if present == 0 {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let Ok(ni_cls) = jenv.find_class(jni_str!("android/net/NetworkInfo")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(creator_obj) = jenv
        .get_static_field(
            &ni_cls,
            jni_str!("CREATOR"),
            jni_sig!("Landroid/os/Parcelable$Creator;"),
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(info_obj) = jenv
        .call_method(
            &creator_obj,
            jni_str!("createFromParcel"),
            jni_sig!("(Landroid/os/Parcel;)Ljava/lang/Object;"),
            &[JValue::Object(reply)],
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };

    if !scrub_network_info(jenv, &info_obj) {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeInt"),
        jni_sig!("(I)V"),
        &[JValue::Int(1)],
    );
    let _ = jenv.call_method(
        &info_obj,
        jni_str!("writeToParcel"),
        jni_sig!("(Landroid/os/Parcel;I)V"),
        &[JValue::Object(reply), JValue::Int(0)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn patch_all_network_info_reply(jenv: &mut Env, reply: &JObject) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(ni_cls) = jenv.find_class(jni_str!("android/net/NetworkInfo")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(creator_obj) = jenv
        .get_static_field(
            &ni_cls,
            jni_str!("CREATOR"),
            jni_sig!("Landroid/os/Parcelable$Creator;"),
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(arr_obj) = jenv
        .call_method(
            reply,
            jni_str!("createTypedArray"),
            jni_sig!("(Landroid/os/Parcelable$Creator;)[Ljava/lang/Object;"),
            &[JValue::Object(&creator_obj)],
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if arr_obj.is_null() {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let Ok(refl_cls) = jenv.find_class(jni_str!("java/lang/reflect/Array")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let len = jenv
        .call_static_method(
            &refl_cls,
            jni_str!("getLength"),
            jni_sig!("(Ljava/lang/Object;)I"),
            &[JValue::Object(&arr_obj)],
        )
        .and_then(|v| v.i())
        .unwrap_or(0);

    let mut changed = false;
    for i in 0..len {
        if let Ok(item) = jenv
            .call_static_method(
                &refl_cls,
                jni_str!("get"),
                jni_sig!("(Ljava/lang/Object;I)Ljava/lang/Object;"),
                &[JValue::Object(&arr_obj), JValue::Int(i)],
            )
            .and_then(|v| v.l())
            && scrub_network_info(jenv, &item)
        {
            changed = true;
        }
        jenv.exception_clear();
    }

    if !changed {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeTypedArray"),
        jni_sig!("([Landroid/os/Parcelable;I)V"),
        &[JValue::Object(&arr_obj), JValue::Int(0)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn patch_install_source_info_reply(jenv: &mut Env, reply: &JObject, installer: &str) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(present) = jenv
        .call_method(reply, jni_str!("readInt"), jni_sig!("()I"), &[])
        .and_then(|v| v.i())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if present == 0 {
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(cls) = jenv.find_class(jni_str!("android/content/pm/InstallSourceInfo")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(creator_obj) = jenv
        .get_static_field(
            &cls,
            jni_str!("CREATOR"),
            jni_sig!("Landroid/os/Parcelable$Creator;"),
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(info_obj) = jenv
        .call_method(
            &creator_obj,
            jni_str!("createFromParcel"),
            jni_sig!("(Landroid/os/Parcel;)Ljava/lang/Object;"),
            &[JValue::Object(reply)],
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if info_obj.is_null() {
        reset_reply_cursor(jenv, reply);
        return;
    }

    if let Ok(pkg_jstr) = jenv.new_string(installer) {
        for field in [
            jni_str!("mInitiatingPackageName"),
            jni_str!("mInstallingPackageName"),
            jni_str!("mOriginatingPackageName"),
            jni_str!("mUpdateOwnerPackageName"),
        ] {
            let _ = jenv.set_field(
                &info_obj,
                field,
                jni_sig!("Ljava/lang/String;"),
                JValue::Object(&pkg_jstr),
            );
            jenv.exception_clear();
        }
    }

    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeInt"),
        jni_sig!("(I)V"),
        &[JValue::Int(1)],
    );
    let _ = jenv.call_method(
        &info_obj,
        jni_str!("writeToParcel"),
        jni_sig!("(Landroid/os/Parcel;I)V"),
        &[JValue::Object(reply), JValue::Int(0)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn split_plmn(plmn: &str) -> (Option<String>, Option<String>) {
    let digits: String = plmn.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 5 {
        let mcc = digits[..3].to_string();
        let mnc = digits[3..].to_string();
        (Some(mcc), Some(mnc))
    } else {
        (None, None)
    }
}

fn patch_subscription_info(jenv: &mut Env, sub_obj: &JObject, cfg: &BinderConfig) -> bool {
    if sub_obj.is_null() {
        return false;
    }
    if let Some(ref plmn) = cfg.carrier_plmn {
        let (mcc_opt, mnc_opt) = split_plmn(plmn);
        if let Some(mcc) = mcc_opt {
            if let Ok(js) = jenv.new_string(&mcc) {
                let _ = jenv.set_field(
                    sub_obj,
                    jni_str!("mMccString"),
                    jni_sig!("Ljava/lang/String;"),
                    JValue::Object(&js),
                );
                jenv.exception_clear();
            }
            if let Ok(mcc_int) = mcc.parse::<i32>() {
                let _ = jenv.set_field(
                    sub_obj,
                    jni_str!("mMcc"),
                    jni_sig!("I"),
                    JValue::Int(mcc_int),
                );
                jenv.exception_clear();
            }
        }
        if let Some(mnc) = mnc_opt {
            if let Ok(js) = jenv.new_string(&mnc) {
                let _ = jenv.set_field(
                    sub_obj,
                    jni_str!("mMncString"),
                    jni_sig!("Ljava/lang/String;"),
                    JValue::Object(&js),
                );
                jenv.exception_clear();
            }
            if let Ok(mnc_int) = mnc.parse::<i32>() {
                let _ = jenv.set_field(
                    sub_obj,
                    jni_str!("mMnc"),
                    jni_sig!("I"),
                    JValue::Int(mnc_int),
                );
                jenv.exception_clear();
            }
        }
    }
    if let Some(ref iso) = cfg.carrier_iso
        && let Ok(js) = jenv.new_string(iso)
    {
        let _ = jenv.set_field(
            sub_obj,
            jni_str!("mCountryIso"),
            jni_sig!("Ljava/lang/String;"),
            JValue::Object(&js),
        );
        jenv.exception_clear();
    }
    if let Some(ref alpha) = cfg.carrier_alpha
        && let Ok(js) = jenv.new_string(alpha)
    {
        let _ = jenv.set_field(
            sub_obj,
            jni_str!("mCarrierName"),
            jni_sig!("Ljava/lang/CharSequence;"),
            JValue::Object(&js),
        );
        jenv.exception_clear();
        let _ = jenv.set_field(
            sub_obj,
            jni_str!("mDisplayName"),
            jni_sig!("Ljava/lang/CharSequence;"),
            JValue::Object(&js),
        );
        jenv.exception_clear();
    }
    true
}

fn patch_subscription_info_reply(jenv: &mut Env, reply: &JObject, cfg: &BinderConfig) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(present) = jenv
        .call_method(reply, jni_str!("readInt"), jni_sig!("()I"), &[])
        .and_then(|v| v.i())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if present == 0 {
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(sub_cls) = jenv.find_class(jni_str!("android/telephony/SubscriptionInfo")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(creator_obj) = jenv
        .get_static_field(
            &sub_cls,
            jni_str!("CREATOR"),
            jni_sig!("Landroid/os/Parcelable$Creator;"),
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(sub_obj) = jenv
        .call_method(
            &creator_obj,
            jni_str!("createFromParcel"),
            jni_sig!("(Landroid/os/Parcel;)Ljava/lang/Object;"),
            &[JValue::Object(reply)],
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };

    if !patch_subscription_info(jenv, &sub_obj, cfg) {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeInt"),
        jni_sig!("(I)V"),
        &[JValue::Int(1)],
    );
    let _ = jenv.call_method(
        &sub_obj,
        jni_str!("writeToParcel"),
        jni_sig!("(Landroid/os/Parcel;I)V"),
        &[JValue::Object(reply), JValue::Int(0)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn patch_subscription_list_reply(jenv: &mut Env, reply: &JObject, cfg: &BinderConfig) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(sub_cls) = jenv.find_class(jni_str!("android/telephony/SubscriptionInfo")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(creator_obj) = jenv
        .get_static_field(
            &sub_cls,
            jni_str!("CREATOR"),
            jni_sig!("Landroid/os/Parcelable$Creator;"),
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(list_obj) = jenv
        .call_method(
            reply,
            jni_str!("createTypedArrayList"),
            jni_sig!("(Landroid/os/Parcelable$Creator;)Ljava/util/ArrayList;"),
            &[JValue::Object(&creator_obj)],
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if list_obj.is_null() {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let size = jenv
        .call_method(&list_obj, jni_str!("size"), jni_sig!("()I"), &[])
        .and_then(|v| v.i())
        .unwrap_or(0);
    if size <= 0 {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let mut changed = false;
    for i in 0..size {
        if let Ok(item) = jenv
            .call_method(
                &list_obj,
                jni_str!("get"),
                jni_sig!("(I)Ljava/lang/Object;"),
                &[JValue::Int(i)],
            )
            .and_then(|v| v.l())
            && patch_subscription_info(jenv, &item, cfg)
        {
            changed = true;
        }
        jenv.exception_clear();
    }

    if !changed {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeTypedList"),
        jni_sig!("(Ljava/util/List;)V"),
        &[JValue::Object(&list_obj)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn rewrite_string_reply(jenv: &mut Env, reply: &JObject, value: &str) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(jstr) = jenv.new_string(value) else {
        reset_reply_cursor(jenv, reply);
        return;
    };
    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeString"),
        jni_sig!("(Ljava/lang/String;)V"),
        &[JValue::Object(&jstr)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
    debug!("BinderProxy spoofed String reply -> '{value}'");
}

fn rewrite_int_reply(jenv: &mut Env, reply: &JObject, value: i32) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }
    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeInt"),
        jni_sig!("(I)V"),
        &[JValue::Int(value)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

/// Installs the pure-Zygisk `BinderProxy.transactNative` hook if the app uses
/// VPN hiding, ADB hiding, Browser Shield, Play Store installer spoofing,
/// live Android ID, or carrier spoofing.
fn patch_memory_info_reply(jenv: &mut Env, reply: &JObject, ram_gb: u32) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(present) = jenv
        .call_method(reply, jni_str!("readInt"), jni_sig!("()I"), &[])
        .and_then(|v| v.i())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if present == 0 {
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(mi_cls) = jenv.find_class(jni_str!("android/app/ActivityManager$MemoryInfo")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(creator_obj) = jenv
        .get_static_field(
            &mi_cls,
            jni_str!("CREATOR"),
            jni_sig!("Landroid/os/Parcelable$Creator;"),
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(info_obj) = jenv
        .call_method(
            &creator_obj,
            jni_str!("createFromParcel"),
            jni_sig!("(Landroid/os/Parcel;)Ljava/lang/Object;"),
            &[JValue::Object(reply)],
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let total_bytes = (i64::from(ram_gb)) * 1024 * 1024 * 1024;
    let avail_bytes = total_bytes * 42 / 100;
    let threshold_bytes = total_bytes / 12;
    let _ = jenv.set_field(
        &info_obj,
        jni_str!("totalMem"),
        jni_sig!("J"),
        JValue::Long(total_bytes),
    );
    let _ = jenv.set_field(
        &info_obj,
        jni_str!("availMem"),
        jni_sig!("J"),
        JValue::Long(avail_bytes),
    );
    let _ = jenv.set_field(
        &info_obj,
        jni_str!("threshold"),
        jni_sig!("J"),
        JValue::Long(threshold_bytes),
    );
    let _ = jenv.set_field(
        &info_obj,
        jni_str!("lowMemory"),
        jni_sig!("Z"),
        JValue::Bool(false),
    );
    jenv.exception_clear();

    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeInt"),
        jni_sig!("(I)V"),
        &[JValue::Int(1)],
    );
    let _ = jenv.call_method(
        &info_obj,
        jni_str!("writeToParcel"),
        jni_sig!("(Landroid/os/Parcel;I)V"),
        &[JValue::Object(reply), JValue::Int(0)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn patch_location_reply(jenv: &mut Env, reply: &JObject, lat: f64, lon: f64) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(present) = jenv
        .call_method(reply, jni_str!("readInt"), jni_sig!("()I"), &[])
        .and_then(|v| v.i())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(loc_cls) = jenv.find_class(jni_str!("android/location/Location")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let loc_obj = if present != 0 {
        let Ok(creator_obj) = jenv
            .get_static_field(
                &loc_cls,
                jni_str!("CREATOR"),
                jni_sig!("Landroid/os/Parcelable$Creator;"),
            )
            .and_then(|v| v.l())
        else {
            jenv.exception_clear();
            reset_reply_cursor(jenv, reply);
            return;
        };
        let Ok(obj) = jenv
            .call_method(
                &creator_obj,
                jni_str!("createFromParcel"),
                jni_sig!("(Landroid/os/Parcel;)Ljava/lang/Object;"),
                &[JValue::Object(reply)],
            )
            .and_then(|v| v.l())
        else {
            jenv.exception_clear();
            reset_reply_cursor(jenv, reply);
            return;
        };
        obj
    } else {
        let Ok(prov) = jenv.new_string("fused") else {
            reset_reply_cursor(jenv, reply);
            return;
        };
        let Ok(obj) = jenv.new_object(
            &loc_cls,
            jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&prov)],
        ) else {
            jenv.exception_clear();
            reset_reply_cursor(jenv, reply);
            return;
        };
        obj
    };
    let _ = jenv.call_method(
        &loc_obj,
        jni_str!("setLatitude"),
        jni_sig!("(D)V"),
        &[JValue::Double(lat)],
    );
    let _ = jenv.call_method(
        &loc_obj,
        jni_str!("setLongitude"),
        jni_sig!("(D)V"),
        &[JValue::Double(lon)],
    );
    let _ = jenv.call_method(
        &loc_obj,
        jni_str!("setAccuracy"),
        jni_sig!("(F)V"),
        &[JValue::Float(12.0)],
    );
    let _ = jenv.call_method(
        &loc_obj,
        jni_str!("setAltitude"),
        jni_sig!("(D)V"),
        &[JValue::Double(18.0)],
    );
    let _ = jenv.call_method(
        &loc_obj,
        jni_str!("setSpeed"),
        jni_sig!("(F)V"),
        &[JValue::Float(0.0)],
    );
    if let Ok(sys_cls) = jenv.find_class(jni_str!("java/lang/System"))
        && let Ok(now_ms) = jenv
            .call_static_method(
                &sys_cls,
                jni_str!("currentTimeMillis"),
                jni_sig!("()J"),
                &[],
            )
            .and_then(|v| v.j())
    {
        let _ = jenv.call_method(
            &loc_obj,
            jni_str!("setTime"),
            jni_sig!("(J)V"),
            &[JValue::Long(now_ms)],
        );
    }
    if let Ok(sc_cls) = jenv.find_class(jni_str!("android/os/SystemClock"))
        && let Ok(elapsed) = jenv
            .call_static_method(
                &sc_cls,
                jni_str!("elapsedRealtimeNanos"),
                jni_sig!("()J"),
                &[],
            )
            .and_then(|v| v.j())
    {
        let _ = jenv.call_method(
            &loc_obj,
            jni_str!("setElapsedRealtimeNanos"),
            jni_sig!("(J)V"),
            &[JValue::Long(elapsed)],
        );
    }
    jenv.exception_clear();

    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeInt"),
        jni_sig!("(I)V"),
        &[JValue::Int(1)],
    );
    let _ = jenv.call_method(
        &loc_obj,
        jni_str!("writeToParcel"),
        jni_sig!("(Landroid/os/Parcel;I)V"),
        &[JValue::Object(reply), JValue::Int(0)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn patch_locale_list_reply(jenv: &mut Env, reply: &JObject, locale_tag: &str) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }
    let bcp47 = locale_tag.replace('_', "-");
    let Ok(ll_cls) = jenv.find_class(jni_str!("android/os/LocaleList")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(tag_jstr) = jenv.new_string(&bcp47) else {
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(ll_obj) = jenv
        .call_static_method(
            &ll_cls,
            jni_str!("forLanguageTags"),
            jni_sig!("(Ljava/lang/String;)Landroid/os/LocaleList;"),
            &[JValue::Object(&tag_jstr)],
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if ll_obj.is_null() {
        reset_reply_cursor(jenv, reply);
        return;
    }
    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeInt"),
        jni_sig!("(I)V"),
        &[JValue::Int(1)],
    );
    let _ = jenv.call_method(
        &ll_obj,
        jni_str!("writeToParcel"),
        jni_sig!("(Landroid/os/Parcel;I)V"),
        &[JValue::Object(reply), JValue::Int(0)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn patch_wifi_info_reply(jenv: &mut Env, reply: &JObject, wifi_mac: &str) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(present) = jenv
        .call_method(reply, jni_str!("readInt"), jni_sig!("()I"), &[])
        .and_then(|v| v.i())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if present == 0 {
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(wi_cls) = jenv.find_class(jni_str!("android/net/wifi/WifiInfo")) else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(creator_obj) = jenv
        .get_static_field(
            &wi_cls,
            jni_str!("CREATOR"),
            jni_sig!("Landroid/os/Parcelable$Creator;"),
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(wi_obj) = jenv
        .call_method(
            &creator_obj,
            jni_str!("createFromParcel"),
            jni_sig!("(Landroid/os/Parcel;)Ljava/lang/Object;"),
            &[JValue::Object(reply)],
        )
        .and_then(|v| v.l())
    else {
        jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    // Preserve Android 11+ privacy redaction (`02:00:00:00:00:00`) when caller lacks LOCAL_MAC_ADDRESS.
    let existing_mac = jenv
        .get_field(&wi_obj, jni_str!("mMacAddress"), jni_sig!("Ljava/lang/String;"))
        .and_then(|v| v.l())
        .ok()
        .filter(|o| !o.is_null())
        .and_then(|o| {
            let jstr = unsafe { JString::from_raw(jenv, o.into_raw()) };
            jstr.try_to_string(jenv).ok()
        });
    jenv.exception_clear();
    if existing_mac.as_deref() == Some("02:00:00:00:00:00") {
        reset_reply_cursor(jenv, reply);
        return;
    }
    if let Ok(mac_str) = jenv.new_string(wifi_mac) {
        let _ = jenv.set_field(
            &wi_obj,
            jni_str!("mMacAddress"),
            jni_sig!("Ljava/lang/String;"),
            JValue::Object(&mac_str),
        );
    }
    jenv.exception_clear();

    let _ = jenv.call_method(
        reply,
        jni_str!("setDataSize"),
        jni_sig!("(I)V"),
        &[JValue::Int(0)],
    );
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeInt"),
        jni_sig!("(I)V"),
        &[JValue::Int(1)],
    );
    let _ = jenv.call_method(
        &wi_obj,
        jni_str!("writeToParcel"),
        jni_sig!("(Landroid/os/Parcel;I)V"),
        &[JValue::Object(reply), JValue::Int(0)],
    );
    jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

pub fn install_binder_hook(
    api: &mut ZygiskApi<V4>,
    env: &EnvUnowned,
    merged: &MergedAppConfig,
) -> bool {
    if !merged.needs_binder_hook() {
        return false;
    }

    let (alpha, plmn, iso) = merged.effective_carrier_info();
    let cfg = BinderConfig {
        hide_vpn: merged.hide_vpn,
        hide_adb: merged.hide_adb,
        browser_spoof: merged.browser_spoof,
        android_id: merged.effective_android_id(),
        device_name: merged.effective_device_name().map(str::to_string),
        spoof_installer: crate::config::field_str(&merged.spoof_installer).map(str::to_string),
        carrier_alpha: alpha.map(str::to_string),
        carrier_plmn: plmn.map(str::to_string),
        carrier_iso: iso.map(|s| s.to_lowercase()),
        ram_gb: merged.ram_gb.filter(|&r| r > 0),
        location: merged.effective_location(),
        locale_tag: merged.effective_locale().map(str::to_string),
        wifi_mac: merged.effective_wifi_mac(),
    };

    let _ = BINDER_CFG.set(cfg.clone());

    let mut methods = [JNINativeMethod {
        name: c"transactNative".as_ptr() as *mut c_char,
        signature: c"(ILandroid/os/Parcel;Landroid/os/Parcel;I)Z".as_ptr() as *mut c_char,
        fnPtr: hooked_transact_native as *mut c_void,
    }];

    let env_copy = unsafe { EnvUnowned::from_raw(env.as_raw()) };
    unsafe {
        api.hook_jni_native_methods(env_copy, jni_str!("android/os/BinderProxy"), &mut methods);
    }

    if methods[0].fnPtr.is_null() || methods[0].fnPtr == (hooked_transact_native as *mut c_void) {
        return false;
    }

    ORIG_TRANSACT_NATIVE.store(methods[0].fnPtr, Ordering::Release);
    info!(
        "Installed pure-Zygisk BinderProxy hook (hide_vpn={}, hide_adb={}, browser={}, aid={}, installer={}, carrier={})",
        cfg.hide_vpn,
        cfg.hide_adb,
        cfg.browser_spoof,
        cfg.android_id.as_deref().unwrap_or("-"),
        cfg.spoof_installer.as_deref().unwrap_or("-"),
        cfg.carrier_plmn.as_deref().unwrap_or("-")
    );
    true
}
