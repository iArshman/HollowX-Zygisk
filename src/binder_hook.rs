// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2026 Muhammad Arshman <itxarshman@gmail.com>
// HollowX: https://github.com/iArshman/HollowX-Zygisk

//! Pure-Zygisk `android/os/BinderProxy.transactNative` interceptor.
//!
//! Uses Zygisk's built-in `hook_jni_native_methods` (zero Xposed / ART hooks) to intercept
//! Binder IPC replies for:
//! - Carrier / SIM identity (`ITelephony` string getters)
//! - VPN transport hiding (`IConnectivityManager.getNetworkCapabilities`)
//! - Play Store installer spoofing (`IPackageManager.getInstallerPackageName`)
//! - ADB / Developer Options hiding (`IContentProvider.call` -> `Settings.Global`)

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::{c_char, c_void};
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Mutex, OnceLock};

use jni::errors::ThrowRuntimeExAndDefault;
use jni::objects::{JByteArray, JObject, JString, JValue};
use jni::sys::{JNIEnv, JNINativeMethod, jboolean, jint, jobject};
use jni::{Env, EnvUnowned, jni_sig, jni_str};
use log::{debug, info};
use zygisk_api::api::{V4, ZygiskApi};

use crate::config::MergedAppConfig;

const TRANSACTION_INTERFACE: i32 = 1_598_968_902; // IBinder.INTERFACE_TRANSACTION
const TRANSACTION_PING: i32 = 1_598_311_760; // IBinder.PING_TRANSACTION
const TRANSACTION_DUMP: i32 = 1_598_246_212; // IBinder.DUMP_TRANSACTION
const FLAG_ONEWAY: i32 = 1;
const DEFAULT_CALL_TRANSACTION: i32 = 21; // IContentProvider.CALL_TRANSACTION fallback

const TRANSPORT_WIFI: i64 = 1;
const TRANSPORT_VPN: i32 = 4;
const NET_CAPABILITY_NOT_VPN: i32 = 15;

#[derive(Clone, Debug)]
struct BinderConfig {
    hide_vpn: bool,
    hide_adb: bool,
    spoof_installer: Option<String>,
    carrier_alpha: Option<String>,
    carrier_plmn: Option<String>,
    carrier_iso: Option<String>,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
enum ServiceKind {
    ContentProvider,
    Connectivity,
    PackageManager,
    Telephony,
    Other,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum MethodAction {
    None,
    ContentCall,
    GetNetworkCapabilities,
    GetInstallerPackageName,
    GetSimCountryIso,
    GetNetworkCountryIso,
    GetSimOperatorNumeric,
    GetNetworkOperator,
    GetSimOperatorName,
    GetNetworkOperatorName,
}

static BINDER_CFG: OnceLock<BinderConfig> = OnceLock::new();
static ORIG_TRANSACT_NATIVE: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static PROXY_CACHE: OnceLock<Mutex<HashMap<i32, ServiceKind>>> = OnceLock::new();
static TX_CACHE: OnceLock<Mutex<HashMap<(u8, i32), MethodAction>>> = OnceLock::new();
static CALL_TX_CODE: OnceLock<i32> = OnceLock::new();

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
    let orig: unsafe extern "C" fn(
        *mut JNIEnv,
        jobject,
        jint,
        jobject,
        jobject,
        jint,
    ) -> jboolean = unsafe { core::mem::transmute(ptr) };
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
    let mut is_target_adb_call = false;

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
                is_target_adb_call = is_adb_settings_call(jenv, &data_obj);
                if !is_target_adb_call {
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
                MethodAction::ContentCall if is_target_adb_call => {
                    patch_adb_settings_reply(jenv, &reply_obj);
                }
                MethodAction::GetNetworkCapabilities => {
                    patch_network_capabilities_reply(jenv, &reply_obj);
                }
                MethodAction::GetInstallerPackageName => {
                    if let Some(ref installer) = cfg.spoof_installer {
                        rewrite_string_reply(jenv, &reply_obj, installer);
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
                _ => {}
            }
            Ok(())
        })
        .resolve::<ThrowRuntimeExAndDefault>();

    orig_ret
}

fn classify_proxy(jenv: &mut Env, proxy: &JObject) -> ServiceKind {
    let sys_cls = match jenv.find_class(jni_str!("java/lang/System")) {
        Ok(c) => c,
        Err(_) => {
            let _ = jenv.exception_clear();
            return ServiceKind::Other;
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
            let _ = jenv.exception_clear();
            return ServiceKind::Other;
        }
    };

    let cache = PROXY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(kind) = guard.get(&hash)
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
            let _ = jenv.exception_clear();
            return ServiceKind::Other;
        }
    };

    let kind = match desc.as_str() {
        "android.content.IContentProvider" => ServiceKind::ContentProvider,
        "android.net.IConnectivityManager" => ServiceKind::Connectivity,
        "android.content.pm.IPackageManager" => ServiceKind::PackageManager,
        "com.android.internal.telephony.ITelephony" => ServiceKind::Telephony,
        _ => ServiceKind::Other,
    };

    if let Ok(mut guard) = cache.lock() {
        if guard.len() > 4096 {
            guard.clear();
        }
        guard.insert(hash, kind);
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
        let _ = jenv.exception_clear();
        DEFAULT_CALL_TRANSACTION
    })
}

fn resolve_action(
    jenv: &mut Env,
    service: ServiceKind,
    code: i32,
    cfg: &BinderConfig,
) -> MethodAction {
    if service == ServiceKind::ContentProvider {
        if !cfg.hide_adb {
            return MethodAction::None;
        }
        return if code == resolve_call_tx_code(jenv) {
            MethodAction::ContentCall
        } else {
            MethodAction::None
        };
    }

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
            if cfg.carrier_alpha.is_none() && cfg.carrier_plmn.is_none() && cfg.carrier_iso.is_none() {
                return MethodAction::None;
            }
            3u8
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
            let _ = jenv.exception_clear();
        }
    } else {
        let _ = jenv.exception_clear();
    }

    let action = match (service, method_name.as_str()) {
        (ServiceKind::Connectivity, "getNetworkCapabilities") => MethodAction::GetNetworkCapabilities,
        (ServiceKind::PackageManager, "getInstallerPackageName") => {
            MethodAction::GetInstallerPackageName
        }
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
            "getNetworkOperator" | "getNetworkOperatorForPhone" | "getNetworkOperatorForSubscription",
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
        _ => MethodAction::None,
    };

    if let Ok(mut guard) = tx_cache.lock() {
        guard.insert((service_key, code), action);
    }

    action
}

fn contains_utf16le(haystack: &[u8], ascii_needle: &str) -> bool {
    let needle_bytes: Vec<u8> = ascii_needle
        .as_bytes()
        .iter()
        .flat_map(|&b| [b, 0u8])
        .collect();
    if needle_bytes.is_empty() || haystack.len() < needle_bytes.len() {
        return false;
    }
    haystack
        .windows(needle_bytes.len())
        .any(|w| w == needle_bytes.as_slice())
}

fn is_adb_settings_call(jenv: &mut Env, data_obj: &JObject) -> bool {
    let Ok(arr_obj) = jenv
        .call_method(data_obj, jni_str!("marshall"), jni_sig!("()[B"), &[])
        .and_then(|v| v.l())
    else {
        let _ = jenv.exception_clear();
        return false;
    };
    if arr_obj.is_null() {
        return false;
    }
    let jba = unsafe { JByteArray::from_raw(jenv, arr_obj.into_raw()) };
    let Ok(bytes) = jenv.convert_byte_array(&jba) else {
        let _ = jenv.exception_clear();
        return false;
    };
    contains_utf16le(&bytes, "settings")
        && contains_utf16le(&bytes, "GET_global")
        && (contains_utf16le(&bytes, "adb_enabled")
            || contains_utf16le(&bytes, "adb_wifi_enabled")
            || contains_utf16le(&bytes, "development_settings_enabled"))
}

fn reset_reply_cursor(jenv: &mut Env, reply: &JObject) {
    let _ = jenv.call_method(reply, jni_str!("setDataPosition"), jni_sig!("(I)V"), &[JValue::Int(0)]);
    let _ = jenv.exception_clear();
}

fn patch_adb_settings_reply(jenv: &mut Env, reply: &JObject) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        let _ = jenv.exception_clear();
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
        let _ = jenv.exception_clear();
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
    let Ok(v) = jenv.new_string("0") else {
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
        let _ = jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }

    let _ = jenv.call_method(reply, jni_str!("setDataSize"), jni_sig!("(I)V"), &[JValue::Int(0)]);
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeBundle"),
        jni_sig!("(Landroid/os/Bundle;)V"),
        &[JValue::Object(&bundle_obj)],
    );
    let _ = jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn patch_network_capabilities_reply(jenv: &mut Env, reply: &JObject) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        let _ = jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }

    let Ok(present) = jenv
        .call_method(reply, jni_str!("readInt"), jni_sig!("()I"), &[])
        .and_then(|v| v.i())
    else {
        let _ = jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if present == 0 {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let Ok(nc_cls) = jenv.find_class(jni_str!("android/net/NetworkCapabilities")) else {
        let _ = jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    let Ok(creator_obj) = jenv
        .get_static_field(&nc_cls, jni_str!("CREATOR"), jni_sig!("Landroid/os/Parcelable$Creator;"))
        .and_then(|v| v.l())
    else {
        let _ = jenv.exception_clear();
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
        let _ = jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    if caps_obj.is_null() {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let has_vpn = jenv
        .call_method(
            &caps_obj,
            jni_str!("hasTransport"),
            jni_sig!("(I)Z"),
            &[JValue::Int(TRANSPORT_VPN)],
        )
        .and_then(|v| v.z())
        .unwrap_or(false);
    if !has_vpn {
        reset_reply_cursor(jenv, reply);
        return;
    }

    let Ok(mut transports) = jenv
        .get_field(&caps_obj, jni_str!("mTransportTypes"), jni_sig!("J"))
        .and_then(|v| v.j())
    else {
        let _ = jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    };
    transports &= !(1i64 << TRANSPORT_VPN);
    if transports == 0 {
        transports = 1i64 << TRANSPORT_WIFI;
    }
    if jenv
        .set_field(
            &caps_obj,
            jni_str!("mTransportTypes"),
            jni_sig!("J"),
            JValue::Long(transports),
        )
        .is_err()
    {
        let _ = jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }

    if let Ok(caps_mask) = jenv
        .get_field(&caps_obj, jni_str!("mCapabilities"), jni_sig!("J"))
        .and_then(|v| v.j())
    {
        let new_mask = caps_mask | (1i64 << NET_CAPABILITY_NOT_VPN);
        let _ = jenv.set_field(
            &caps_obj,
            jni_str!("mCapabilities"),
            jni_sig!("J"),
            JValue::Long(new_mask),
        );
    }
    let _ = jenv.exception_clear();

    let _ = jenv.call_method(reply, jni_str!("setDataSize"), jni_sig!("(I)V"), &[JValue::Int(0)]);
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(reply, jni_str!("writeInt"), jni_sig!("(I)V"), &[JValue::Int(1)]);
    let _ = jenv.call_method(
        &caps_obj,
        jni_str!("writeToParcel"),
        jni_sig!("(Landroid/os/Parcel;I)V"),
        &[JValue::Object(reply), JValue::Int(0)],
    );
    let _ = jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
}

fn rewrite_string_reply(jenv: &mut Env, reply: &JObject, value: &str) {
    reset_reply_cursor(jenv, reply);
    if jenv
        .call_method(reply, jni_str!("readException"), jni_sig!("()V"), &[])
        .is_err()
    {
        let _ = jenv.exception_clear();
        reset_reply_cursor(jenv, reply);
        return;
    }
    let Ok(jstr) = jenv.new_string(value) else {
        reset_reply_cursor(jenv, reply);
        return;
    };
    let _ = jenv.call_method(reply, jni_str!("setDataSize"), jni_sig!("(I)V"), &[JValue::Int(0)]);
    reset_reply_cursor(jenv, reply);
    let _ = jenv.call_method(reply, jni_str!("writeNoException"), jni_sig!("()V"), &[]);
    let _ = jenv.call_method(
        reply,
        jni_str!("writeString"),
        jni_sig!("(Ljava/lang/String;)V"),
        &[JValue::Object(&jstr)],
    );
    let _ = jenv.exception_clear();
    reset_reply_cursor(jenv, reply);
    debug!("BinderProxy spoofed String reply -> '{value}'");
}

/// Installs the pure-Zygisk `BinderProxy.transactNative` hook if the app uses
/// VPN hiding, ADB hiding, Play Store installer spoofing, or carrier spoofing.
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
        spoof_installer: crate::config::field_str(&merged.spoof_installer).map(str::to_string),
        carrier_alpha: alpha.map(str::to_string),
        carrier_plmn: plmn.map(str::to_string),
        carrier_iso: iso.map(|s| s.to_lowercase()),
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

    if methods[0].fnPtr.is_null()
        || methods[0].fnPtr == (hooked_transact_native as *mut c_void)
    {
        return false;
    }

    ORIG_TRANSACT_NATIVE.store(methods[0].fnPtr, Ordering::Release);
    info!(
        "Installed pure-Zygisk BinderProxy hook (hide_vpn={}, hide_adb={}, installer={}, carrier={})",
        cfg.hide_vpn,
        cfg.hide_adb,
        cfg.spoof_installer.as_deref().unwrap_or("-"),
        cfg.carrier_plmn.as_deref().unwrap_or("-")
    );
    true
}
