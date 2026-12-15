// SPDX-License-Identifier: GPL-3.0-or-later
// HollowX Clean-Room Widevine MediaDrm Spoofer

use std::ffi::{c_char, c_void};
use std::mem::ManuallyDrop;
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
static ORIG_GET_PROP_STRING: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());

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
        let mut is_security_level = false;
        let mut spoofed_str: Option<jstring> = None;

        let mut unowned = unsafe { EnvUnowned::from_raw(raw_env) };
        unowned
            .with_env(|jenv| -> Result<(), jni::errors::Error> {
                let wrapped = ManuallyDrop::new(unsafe { JString::from_raw(jenv, prop_name) });
                if let Ok(key) = wrapped.try_to_string(jenv)
                    && key == "securityLevel"
                {
                    is_security_level = true;
                    let level_text = if DRM_IS_L3.load(Ordering::Acquire) {
                        "L3"
                    } else {
                        "L1"
                    };
                    if let Ok(js) = jenv.new_string(level_text) {
                        spoofed_str = Some(js.into_raw());
                    }
                }
                Ok(())
            })
            .resolve::<ThrowRuntimeExAndDefault>();

        if is_security_level && let Some(res) = spoofed_str {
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

/// Hooks `android/media/MediaDrm` for the current app process when configured with `"L1"` or `"L3"`.
pub fn install_drm_hook(api: &mut ZygiskApi<V4>, env: &EnvUnowned, level: &str) -> bool {
    let is_l3 = level.eq_ignore_ascii_case("L3");
    if !level.eq_ignore_ascii_case("L1") && !is_l3 {
        warn!("Unsupported drm_security_level '{level}', expected 'L1' or 'L3'");
        return false;
    }

    DRM_LEVEL_INT.store(if is_l3 { 1 } else { 3 }, Ordering::Release);
    DRM_IS_L3.store(is_l3, Ordering::Release);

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

    info!(
        "Installed Widevine MediaDrm hook (level={})",
        if is_l3 { "L3" } else { "L1" }
    );
    true
}
