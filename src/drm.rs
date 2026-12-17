// SPDX-License-Identifier: GPL-3.0-or-later
// HollowX Clean-Room Widevine MediaDrm Spoofer

use std::ffi::{c_char, c_void};
use std::mem::ManuallyDrop;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, Ordering};

use jni::EnvUnowned;
use jni::errors::ThrowRuntimeExAndDefault;
use jni::jni_str;
use jni::objects::JString;
use jni::sys::{JNIEnv, JNINativeMethod, jbyteArray, jint, jobject, jstring};
use log::{info, warn};
use zygisk_api::api::{V4, ZygiskApi};

static DRM_LEVEL_INT: AtomicI32 = AtomicI32::new(3);
static DRM_IS_L3: AtomicBool = AtomicBool::new(false);
static DRM_UNIQUE_ID: OnceLock<[u8; 32]> = OnceLock::new();
static DRM_SYSTEM_ID: OnceLock<String> = OnceLock::new();

static ORIG_GET_PROP_STRING: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_GET_PROP_BYTES: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());

fn derive_drm_identity(seed: &str) -> ([u8; 32], String) {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in seed.as_bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x1000_0000_01b3);
    }
    let mut out = [0u8; 32];
    for chunk in out.chunks_exact_mut(8) {
        h = h.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = h;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        chunk.copy_from_slice(&z.to_le_bytes());
    }
    let sys_num = 20000 + (u32::from_le_bytes([out[0], out[1], out[2], out[3]]) % 9999);
    (out, sys_num.to_string())
}

unsafe extern "C" fn hooked_get_security_level(_env: *mut JNIEnv, _thiz: jobject) -> jint {
    DRM_LEVEL_INT.load(Ordering::Acquire)
}

unsafe extern "C" fn hooked_get_security_level_session(
    _env: *mut JNIEnv,
    _thiz: jobject,
    _session_id: jbyteArray,
) -> jint {
    DRM_LEVEL_INT.load(Ordering::Acquire)
}

unsafe extern "C" fn hooked_get_property_string(
    raw_env: *mut JNIEnv,
    thiz: jobject,
    prop_name: jstring,
) -> jstring {
    if !raw_env.is_null() && !prop_name.is_null() {
        let mut handled = false;
        let mut spoofed_str: Option<jstring> = None;

        let mut unowned = unsafe { EnvUnowned::from_raw(raw_env) };
        unowned
            .with_env(|jenv| -> Result<(), jni::errors::Error> {
                let wrapped = ManuallyDrop::new(unsafe { JString::from_raw(jenv, prop_name) });
                if let Ok(key) = wrapped.try_to_string(jenv) {
                    if key == "securityLevel" {
                        handled = true;
                        let level_text = if DRM_IS_L3.load(Ordering::Acquire) {
                            "L3"
                        } else {
                            "L1"
                        };
                        if let Ok(js) = jenv.new_string(level_text) {
                            spoofed_str = Some(js.into_raw());
                        }
                    } else if key == "systemId"
                        && let Some(sys_id) = DRM_SYSTEM_ID.get()
                    {
                        handled = true;
                        if let Ok(js) = jenv.new_string(sys_id) {
                            spoofed_str = Some(js.into_raw());
                        }
                    }
                }
                Ok(())
            })
            .resolve::<ThrowRuntimeExAndDefault>();

        if handled && let Some(res) = spoofed_str {
            return res;
        }
    }

    let orig_ptr = ORIG_GET_PROP_STRING.load(Ordering::Acquire);
    if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*mut JNIEnv, jobject, jstring) -> jstring =
            unsafe { core::mem::transmute(orig_ptr) };
        return unsafe { orig(raw_env, thiz, prop_name) };
    }
    core::ptr::null_mut()
}

unsafe extern "C" fn hooked_get_property_byte_array(
    raw_env: *mut JNIEnv,
    thiz: jobject,
    prop_name: jstring,
) -> jbyteArray {
    if !raw_env.is_null() && !prop_name.is_null() {
        let mut is_device_unique_id = false;
        let mut spoofed_bytes: Option<jbyteArray> = None;

        let mut unowned = unsafe { EnvUnowned::from_raw(raw_env) };
        unowned
            .with_env(|jenv| -> Result<(), jni::errors::Error> {
                let wrapped = ManuallyDrop::new(unsafe { JString::from_raw(jenv, prop_name) });
                if let Ok(key) = wrapped.try_to_string(jenv)
                    && key == "deviceUniqueId"
                    && let Some(id_bytes) = DRM_UNIQUE_ID.get()
                {
                    is_device_unique_id = true;
                    if let Ok(arr) = jenv.byte_array_from_slice(id_bytes) {
                        spoofed_bytes = Some(arr.into_raw());
                    }
                }
                Ok(())
            })
            .resolve::<ThrowRuntimeExAndDefault>();

        if is_device_unique_id && let Some(res) = spoofed_bytes {
            return res;
        }
    }

    let orig_ptr = ORIG_GET_PROP_BYTES.load(Ordering::Acquire);
    if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*mut JNIEnv, jobject, jstring) -> jbyteArray =
            unsafe { core::mem::transmute(orig_ptr) };
        return unsafe { orig(raw_env, thiz, prop_name) };
    }
    core::ptr::null_mut()
}

/// Hooks `android/media/MediaDrm` for the current app process when configured with `"L1"` or `"L3"`.
pub fn install_drm_hook(
    api: &mut ZygiskApi<V4>,
    env: &EnvUnowned,
    level: &str,
    identity_seed: &str,
) -> bool {
    let is_l3 = level.eq_ignore_ascii_case("L3");
    if !level.eq_ignore_ascii_case("L1") && !is_l3 {
        warn!("Unsupported drm_security_level '{level}', expected 'L1' or 'L3'");
        return false;
    }

    DRM_LEVEL_INT.store(if is_l3 { 1 } else { 3 }, Ordering::Release);
    DRM_IS_L3.store(is_l3, Ordering::Release);
    let (unique_id, system_id) = derive_drm_identity(identity_seed);
    let _ = DRM_UNIQUE_ID.set(unique_id);
    let _ = DRM_SYSTEM_ID.set(system_id);

    let mut methods = [
        JNINativeMethod {
            name: c"getSecurityLevel".as_ptr() as *mut c_char,
            signature: c"()I".as_ptr() as *mut c_char,
            fnPtr: hooked_get_security_level as *mut c_void,
        },
        JNINativeMethod {
            name: c"getSecurityLevel".as_ptr() as *mut c_char,
            signature: c"([B)I".as_ptr() as *mut c_char,
            fnPtr: hooked_get_security_level_session as *mut c_void,
        },
        JNINativeMethod {
            name: c"getPropertyString".as_ptr() as *mut c_char,
            signature: c"(Ljava/lang/String;)Ljava/lang/String;".as_ptr() as *mut c_char,
            fnPtr: hooked_get_property_string as *mut c_void,
        },
        JNINativeMethod {
            name: c"getPropertyByteArray".as_ptr() as *mut c_char,
            signature: c"(Ljava/lang/String;)[B".as_ptr() as *mut c_char,
            fnPtr: hooked_get_property_byte_array as *mut c_void,
        },
    ];

    let env_copy = unsafe { EnvUnowned::from_raw(env.as_raw()) };
    unsafe {
        api.hook_jni_native_methods(
            env_copy,
            jni_str!("android/media/MediaDrm"),
            &mut methods,
        );
    }

    if !methods[2].fnPtr.is_null()
        && methods[2].fnPtr != (hooked_get_property_string as *mut c_void)
    {
        ORIG_GET_PROP_STRING.store(methods[2].fnPtr, Ordering::Release);
    }
    if !methods[3].fnPtr.is_null()
        && methods[3].fnPtr != (hooked_get_property_byte_array as *mut c_void)
    {
        ORIG_GET_PROP_BYTES.store(methods[3].fnPtr, Ordering::Release);
    }

    info!(
        "Installed Widevine MediaDrm hook (level={}, deviceUniqueId spoofed)",
        if is_l3 { "L3" } else { "L1" }
    );
    true
}
