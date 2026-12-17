// SPDX-License-Identifier: GPL-3.0-or-later
// HollowX Browser & WebView Full Shield (User-Agent, Properties & Identity Alignment)

use std::sync::Mutex;

use jni::errors::ThrowRuntimeExAndDefault;
use jni::objects::JValue;
use jni::{Env, EnvUnowned, jni_sig, jni_str};
use log::{debug, info};

use crate::config::{MergedAppConfig, field_str};

static PENDING_HTTP_AGENT: Mutex<Option<String>> = Mutex::new(None);

fn build_http_agent(merged: &MergedAppConfig) -> Option<String> {
    if !merged.browser_spoof {
        return None;
    }
    let rel = field_str(&merged.android_version).unwrap_or("14");
    let model = field_str(&merged.model).unwrap_or("Pixel 8 Pro");
    let build_id = field_str(&merged.build_id).unwrap_or("AP2A.240905.003");
    Some(format!(
        "Dalvik/2.1.0 (Linux; U; Android {rel}; {model} Build/{build_id})"
    ))
}

/// Applies Java-layer Browser / WebView identity properties (`http.agent`) during `pre_app_specialize`.
pub fn apply_browser_spoof(env: &mut EnvUnowned, merged: &MergedAppConfig) {
    let Some(agent) = build_http_agent(merged) else {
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
            let _ = jenv.exception_clear();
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
