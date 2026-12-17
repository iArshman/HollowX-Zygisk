// SPDX-License-Identifier: GPL-3.0-or-later
// HollowX Locale & TimeZone Runtime Spoofer (Java + Resources + Native TZ)

use std::sync::Mutex;

use jni::errors::ThrowRuntimeExAndDefault;
use jni::objects::{JObject, JValue};
use jni::{Env, EnvUnowned, jni_sig, jni_str};
use log::{debug, info};

use crate::config::MergedAppConfig;

static PENDING_LOCALE_TZ: Mutex<Option<(Option<String>, Option<String>)>> = Mutex::new(None);

/// Overrides `java.util.Locale`, `android.os.LocaleList`, `java.util.TimeZone`,
/// Java system properties (`user.language`, `user.country`, `user.timezone`),
/// and native `TZ`/`tzset()` during `pre_app_specialize`.
pub fn apply_locale_and_timezone(env: &mut EnvUnowned, merged: &MergedAppConfig) {
    let locale = merged.effective_locale().map(str::to_string);
    let timezone = merged.effective_timezone().map(str::to_string);

    if locale.is_none() && timezone.is_none() {
        return;
    }

    if let Ok(mut guard) = PENDING_LOCALE_TZ.lock() {
        *guard = Some((locale.clone(), timezone.clone()));
    }

    apply_inner(env, locale.as_deref(), timezone.as_deref(), false);
}

/// Re-applies `Locale`, `LocaleList`, `Resources.getSystem()`, and `TimeZone` after `appSpecialize`.
pub fn reapply_in_post_specialize(env: &mut EnvUnowned) {
    let saved = match PENDING_LOCALE_TZ.lock() {
        Ok(mut guard) => guard.take(),
        Err(_) => None,
    };
    if let Some((locale, timezone)) = saved {
        apply_inner(env, locale.as_deref(), timezone.as_deref(), true);
    }
}

fn apply_inner(
    env: &mut EnvUnowned,
    locale: Option<&str>,
    timezone: Option<&str>,
    update_resources: bool,
) {
    env.with_env(|jenv| -> Result<(), jni::errors::Error> {
        if let Some(tag) = locale
            && !tag.trim().is_empty()
        {
            let clean = tag.trim();
            if let Err(err) = set_java_locale(jenv, clean, update_resources) {
                let _ = jenv.exception_clear();
                debug!("Locale override skipped for '{clean}': {err:?}");
            } else {
                info!("Java Locale + LocaleList spoofed to '{clean}'");
            }
        }
        if let Some(tz) = timezone
            && !tz.trim().is_empty()
        {
            let clean = tz.trim();
            crate::sys::setenv_tz(clean);
            if let Err(err) = set_java_timezone(jenv, clean) {
                let _ = jenv.exception_clear();
                debug!("TimeZone override skipped for '{clean}': {err:?}");
            } else {
                info!("Java + Native TimeZone spoofed to '{clean}'");
            }
        }
        Ok(())
    })
    .resolve::<ThrowRuntimeExAndDefault>();
}

fn set_java_sysprop(jenv: &mut Env, key: &str, val: &str) {
    let Ok(sys_cls) = jenv.find_class(jni_str!("java/lang/System")) else {
        let _ = jenv.exception_clear();
        return;
    };
    let (Ok(k), Ok(v)) = (jenv.new_string(key), jenv.new_string(val)) else {
        let _ = jenv.exception_clear();
        return;
    };
    let _ = jenv.call_static_method(
        &sys_cls,
        jni_str!("setProperty"),
        jni_sig!("(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;"),
        &[JValue::Object(&k), JValue::Object(&v)],
    );
    let _ = jenv.exception_clear();
}

fn set_java_locale(
    jenv: &mut Env,
    language_tag: &str,
    update_resources: bool,
) -> Result<(), jni::errors::Error> {
    let bcp47 = language_tag.replace('_', "-");
    let locale_cls = jenv.find_class(jni_str!("java/util/Locale"))?;
    let tag_jstr = jenv.new_string(&bcp47)?;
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

    // Keep user.language & user.country in sync
    let mut parts = bcp47.split('-');
    if let Some(lang) = parts.next()
        && !lang.is_empty()
    {
        set_java_sysprop(jenv, "user.language", lang);
    }
    if let Some(country) = parts.next()
        && country.len() == 2
        && country.bytes().all(|b| b.is_ascii_alphabetic())
    {
        set_java_sysprop(jenv, "user.country", &country.to_ascii_uppercase());
    }

    // Update android.os.LocaleList default (API 24+)
    let mut locale_list_obj: Option<JObject> = None;
    if let Ok(ll_cls) = jenv.find_class(jni_str!("android/os/LocaleList")) {
        if let Ok(arr) = jenv.new_object_array(1, &locale_cls, &locale_obj) {
            if let Ok(ll) = jenv.new_object(
                &ll_cls,
                jni_sig!("([Ljava/util/Locale;)V"),
                &[JValue::Object(&arr)],
            ) {
                let _ = jenv.call_static_method(
                    &ll_cls,
                    jni_str!("setDefault"),
                    jni_sig!("(Landroid/os/LocaleList;)V"),
                    &[JValue::Object(&ll)],
                );
                locale_list_obj = Some(ll);
            }
        }
        let _ = jenv.exception_clear();
    } else {
        let _ = jenv.exception_clear();
    }

    // Update system Resources Configuration in post_app_specialize so WebView / Context sees it
    if update_resources {
        if let Ok(res_cls) = jenv.find_class(jni_str!("android/content/res/Resources")) {
            if let Ok(sys_res) = jenv
                .call_static_method(
                    &res_cls,
                    jni_str!("getSystem"),
                    jni_sig!("()Landroid/content/res/Resources;"),
                    &[],
                )
                .and_then(|v| v.l())
                && !sys_res.is_null()
            {
                if let Ok(cfg_obj) = jenv
                    .call_method(
                        &sys_res,
                        jni_str!("getConfiguration"),
                        jni_sig!("()Landroid/content/res/Configuration;"),
                        &[],
                    )
                    .and_then(|v| v.l())
                    && !cfg_obj.is_null()
                {
                    if let Some(ref ll) = locale_list_obj {
                        let _ = jenv.call_method(
                            &cfg_obj,
                            jni_str!("setLocales"),
                            jni_sig!("(Landroid/os/LocaleList;)V"),
                            &[JValue::Object(ll)],
                        );
                        let _ = jenv.exception_clear();
                    }
                    let _ = jenv.call_method(
                        &cfg_obj,
                        jni_str!("setLocale"),
                        jni_sig!("(Ljava/util/Locale;)V"),
                        &[JValue::Object(&locale_obj)],
                    );
                    let _ = jenv.exception_clear();
                    let metrics = jenv
                        .call_method(
                            &sys_res,
                            jni_str!("getDisplayMetrics"),
                            jni_sig!("()Landroid/util/DisplayMetrics;"),
                            &[],
                        )
                        .and_then(|v| v.l())
                        .unwrap_or_else(|_| JObject::null());
                    let _ = jenv.call_method(
                        &sys_res,
                        jni_str!("updateConfiguration"),
                        jni_sig!("(Landroid/content/res/Configuration;Landroid/util/DisplayMetrics;)V"),
                        &[JValue::Object(&cfg_obj), JValue::Object(&metrics)],
                    );
                }
            }
            let _ = jenv.exception_clear();
        } else {
            let _ = jenv.exception_clear();
        }
    }

    Ok(())
}

fn set_java_timezone(jenv: &mut Env, tz_id: &str) -> Result<(), jni::errors::Error> {
    set_java_sysprop(jenv, "user.timezone", tz_id);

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
