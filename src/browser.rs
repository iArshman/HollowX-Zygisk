// SPDX-License-Identifier: GPL-3.0-or-later
// HollowX Browser & WebView Full Shield (User-Agent, Properties & Identity Alignment)

use std::sync::Mutex;

use jni::errors::ThrowRuntimeExAndDefault;
use jni::objects::JValue;
use jni::{Env, EnvUnowned, jni_sig, jni_str};
use log::{debug, info};

use crate::config::{MergedAppConfig, field_str};

static PENDING_HTTP_AGENT: Mutex<Option<String>> = Mutex::new(None);

fn read_build_string_field(
    jenv: &mut Env,
    class_name: &jni::strings::JNIStr,
    field_name: &jni::strings::JNIStr,
) -> Option<String> {
    let cls = jenv.find_class(class_name).ok()?;
    let obj = jenv
        .get_static_field(&cls, field_name, jni_sig!("Ljava/lang/String;"))
        .and_then(|v| v.l())
        .ok()?;
    if obj.is_null() {
        jenv.exception_clear();
        return None;
    }
    let jstr = unsafe { jni::objects::JString::from_raw(jenv, obj.into_raw()) };
    let val = jstr.try_to_string(jenv).ok();
    jenv.exception_clear();
    val.filter(|s| !s.is_empty() && s != "unknown")
}

fn build_http_agent(env: &mut EnvUnowned, merged: &MergedAppConfig) -> Option<String> {
    if !merged.browser_spoof {
        return None;
    }
    let cfg_rel = field_str(&merged.android_version).map(str::to_string);
    let cfg_model = field_str(&merged.model).map(str::to_string);
    let cfg_build_id = field_str(&merged.build_id).map(str::to_string);
    if cfg_rel.is_none() && cfg_model.is_none() && cfg_build_id.is_none() {
        // Avoid inventing a mismatched Pixel 8 Pro / Android 14 identity when unset.
        return None;
    }

    let mut host_rel = None;
    let mut host_model = None;
    let mut host_build_id = None;
    env.with_env(|jenv| -> Result<(), jni::errors::Error> {
        if cfg_rel.is_none() {
            host_rel = read_build_string_field(
                jenv,
                jni_str!("android/os/Build$VERSION"),
                jni_str!("RELEASE"),
            );
        }
        if cfg_model.is_none() {
            host_model = read_build_string_field(
                jenv,
                jni_str!("android/os/Build"),
                jni_str!("MODEL"),
            );
        }
        if cfg_build_id.is_none() {
            host_build_id = read_build_string_field(
                jenv,
                jni_str!("android/os/Build"),
                jni_str!("ID"),
            );
        }
        Ok(())
    })
    .resolve::<ThrowRuntimeExAndDefault>();

    let rel = cfg_rel.or(host_rel)?;
    let model = cfg_model.or(host_model)?;
    let build_id = cfg_build_id.or(host_build_id)?;
    Some(format!(
        "Dalvik/2.1.0 (Linux; U; Android {rel}; {model} Build/{build_id})"
    ))
}

/// Applies Java-layer Browser / WebView identity properties (`http.agent`) during `pre_app_specialize`.
pub fn apply_browser_spoof(env: &mut EnvUnowned, merged: &MergedAppConfig) {
    let Some(agent) = build_http_agent(env, merged) else {
        return;
    };

    if let Ok(mut guard) = PENDING_HTTP_AGENT.lock() {
        *guard = Some(agent.clone());
    }

    set_http_agent(env, &agent);
}

/// Re-applies `http.agent` in `post_app_specialize` after Zygote finishes specialization.
pub fn reapply_in_post_specialize(env: &mut EnvUnowned) {
    let saved = match PENDING_HTTP_AGENT.lock() {
        Ok(mut guard) => guard.take(),
        Err(_) => None,
    };
    if let Some(agent) = saved {
        set_http_agent(env, &agent);
    }
}

fn set_http_agent(env: &mut EnvUnowned, agent: &str) {
    env.with_env(|jenv| -> Result<(), jni::errors::Error> {
        if let Err(err) = set_sys_prop(jenv, "http.agent", agent) {
            jenv.exception_clear();
            debug!("Browser http.agent override skipped: {err:?}");
        } else {
            info!("Browser http.agent spoofed to '{agent}'");
        }
        Ok(())
    })
    .resolve::<ThrowRuntimeExAndDefault>();
}

fn set_sys_prop(jenv: &mut Env, key: &str, value: &str) -> Result<(), jni::errors::Error> {
    let sys_cls = jenv.find_class(jni_str!("java/lang/System"))?;
    let k = jenv.new_string(key)?;
    let v = jenv.new_string(value)?;
    jenv.call_static_method(
        &sys_cls,
        jni_str!("setProperty"),
        jni_sig!("(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;"),
        &[JValue::Object(&k), JValue::Object(&v)],
    )?;
    Ok(())
}
