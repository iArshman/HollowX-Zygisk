// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2026 Muhammad Arshman <itxarshman@gmail.com>
// HollowX: https://github.com/iArshman/HollowX-Zygisk

//! Pure-Zygisk per-app Java `Locale` and `TimeZone` override (zero Xposed/ART hooks).

use std::sync::Mutex;

use jni::{
    Env, EnvUnowned,
    errors::ThrowRuntimeExAndDefault,
    jni_sig, jni_str,
    objects::JValue,
};
use log::{debug, info};

use crate::config::MergedAppConfig;

static PENDING_LOCALE_TZ: Mutex<Option<(Option<String>, Option<String>)>> = Mutex::new(None);

/// Applies Java `Locale.setDefault()` and `TimeZone.setDefault()` during `pre_app_specialize`
/// and saves values so `post_app_specialize` can re-enforce them after Zygote specialization.
pub fn apply_locale_and_timezone(env: &mut EnvUnowned, merged: &MergedAppConfig) {
    let locale = merged.effective_locale().map(|s| s.replace('_', "-"));
    let timezone = merged.effective_timezone().map(str::to_string);

    if locale.is_none() && timezone.is_none() {
        return;
    }

    if let Ok(mut guard) = PENDING_LOCALE_TZ.lock() {
        *guard = Some((locale.clone(), timezone.clone()));
    }

    apply_inner(env, locale.as_deref(), timezone.as_deref());
}

/// Re-applies saved `Locale` and `TimeZone` after `appSpecialize` completes.
pub fn reapply_in_post_specialize(env: &mut EnvUnowned) {
    let saved = match PENDING_LOCALE_TZ.lock() {
        Ok(mut guard) => guard.take(),
        Err(_) => None,
    };
    if let Some((locale, timezone)) = saved {
        apply_inner(env, locale.as_deref(), timezone.as_deref());
    }
}

fn apply_inner(env: &mut EnvUnowned, locale: Option<&str>, timezone: Option<&str>) {
    env.with_env(|jenv| -> Result<(), jni::errors::Error> {
        if let Some(tag) = locale
            && !tag.trim().is_empty()
        {
            if let Err(err) = set_java_locale(jenv, tag.trim()) {
                debug!("Locale override skipped for '{tag}': {err:?}");
            } else {
                info!("Java Locale spoofed to '{tag}'");
            }
        }
        if let Some(tz) = timezone
            && !tz.trim().is_empty()
        {
            if let Err(err) = set_java_timezone(jenv, tz.trim()) {
                debug!("TimeZone override skipped for '{tz}': {err:?}");
            } else {
                info!("Java TimeZone spoofed to '{tz}'");
            }
        }
        Ok(())
    })
    .resolve::<ThrowRuntimeExAndDefault>();
}

fn set_java_locale(jenv: &mut Env, language_tag: &str) -> Result<(), jni::errors::Error> {
    let locale_cls = jenv.find_class(jni_str!("java/util/Locale"))?;
    let tag_jstr = jenv.new_string(language_tag)?;
    let locale_obj = jenv
        .call_static_method(
            &locale_cls,
            jni_str!("forLanguageTag"),
            jni_sig!("(Ljava/lang/String;)Ljava/util/Locale;"),
            &[JValue::Object(&tag_jstr)],
        )?
        .l()?;
    if locale_obj.is_null() {
        return Ok(());
    }
    jenv.call_static_method(
        &locale_cls,
        jni_str!("setDefault"),
        jni_sig!("(Ljava/util/Locale;)V"),
        &[JValue::Object(&locale_obj)],
    )?;
    Ok(())
}

fn set_java_timezone(jenv: &mut Env, tz_id: &str) -> Result<(), jni::errors::Error> {
    let tz_cls = jenv.find_class(jni_str!("java/util/TimeZone"))?;
    let tz_jstr = jenv.new_string(tz_id)?;
    let tz_obj = jenv
        .call_static_method(
            &tz_cls,
            jni_str!("getTimeZone"),
            jni_sig!("(Ljava/lang/String;)Ljava/util/TimeZone;"),
            &[JValue::Object(&tz_jstr)],
        )?
        .l()?;
    if tz_obj.is_null() {
        return Ok(());
    }
    jenv.call_static_method(
        &tz_cls,
        jni_str!("setDefault"),
        jni_sig!("(Ljava/util/TimeZone;)V"),
        &[JValue::Object(&tz_obj)],
    )?;
    Ok(())
}
