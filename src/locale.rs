// SPDX-License-Identifier: GPL-3.0-or-later
// HollowX Clean-Room Locale, TimeZone, ULocale & Carrier MCC/MNC Override

use std::sync::Mutex;

use jni::errors::ThrowRuntimeExAndDefault;
use jni::objects::{JObject, JValue};
use jni::{Env, EnvUnowned, jni_sig, jni_str};
use log::{debug, info};

use crate::config::MergedAppConfig;

type PendingLocaleState = (Option<String>, Option<String>, Option<(i32, i32)>);
static PENDING_LOCALE_TZ: Mutex<Option<PendingLocaleState>> = Mutex::new(None);

fn parse_mcc_mnc(plmn: Option<&str>) -> Option<(i32, i32)> {
    let s = plmn?.trim();
    if s.len() < 5 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mcc = s[0..3].parse::<i32>().ok()?;
    let mnc = s[3..].parse::<i32>().ok()?;
    Some((mcc, mnc))
}

/// Overrides `java.util.Locale`, `android.icu.util.ULocale`, `android.os.LocaleList`,
/// `java.util.TimeZone`, Java system properties, and native `TZ`/`tzset()` during `pre_app_specialize`.
pub fn apply_locale_and_timezone(env: &mut EnvUnowned, merged: &MergedAppConfig) {
    let locale = merged.effective_locale().map(str::to_string);
    let timezone = merged.effective_timezone().map(str::to_string);
    let (_, plmn, _) = merged.effective_carrier_info();
    let mcc_mnc = parse_mcc_mnc(plmn);
    if locale.is_none() && timezone.is_none() && mcc_mnc.is_none() {
        return;
    }
    if let Ok(mut guard) = PENDING_LOCALE_TZ.lock() {
        *guard = Some((locale.clone(), timezone.clone(), mcc_mnc));
    }
    apply_inner(env, locale.as_deref(), timezone.as_deref(), mcc_mnc, false);
}

/// Re-applies `Locale`, `ULocale`, `LocaleList`, `Resources.getSystem()` (with MCC/MNC),
/// and `TimeZone` after `appSpecialize`.
pub fn reapply_in_post_specialize(env: &mut EnvUnowned) {
    let saved = match PENDING_LOCALE_TZ.lock() {
        Ok(mut guard) => guard.take(),
        Err(_) => None,
    };
    if let Some((locale, timezone, mcc_mnc)) = saved {
        apply_inner(env, locale.as_deref(), timezone.as_deref(), mcc_mnc, true);
    }
}

fn apply_inner(
    env: &mut EnvUnowned,
    locale: Option<&str>,
    timezone: Option<&str>,
    mcc_mnc: Option<(i32, i32)>,
    update_resources: bool,
) {
    env.with_env(|jenv| -> Result<(), jni::errors::Error> {
        if let Some(tag) = locale
            && !tag.trim().is_empty()
        {
            let clean = tag.trim();
            if let Err(err) = set_java_locale(jenv, clean, mcc_mnc, update_resources) {
                let _ = jenv.exception_clear();
                debug!("Locale override skipped for \x27{clean}\x27: {err:?}");
            } else {
                info!("Java Locale + ULocale + LocaleList spoofed to \x27{clean}\x27");
            }
        } else if update_resources && let Some((mcc, mnc)) = mcc_mnc {
            update_resources_mcc_mnc(jenv, None, None, Some((mcc, mnc)));
        }

        if let Some(tz) = timezone
            && !tz.trim().is_empty()
        {
            let clean = tz.trim();
            crate::sys::setenv_tz(clean);
            if let Err(err) = set_java_timezone(jenv, clean) {
                let _ = jenv.exception_clear();
                debug!("TimeZone override skipped for \x27{clean}\x27: {err:?}");
            } else {
                info!("Java + Native TimeZone spoofed to \x27{clean}\x27");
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

fn try_set_ulocale(jenv: &mut Env, bcp47: &str) {
    let Ok(uloc_cls) = jenv.find_class(jni_str!("android/icu/util/ULocale")) else {
        let _ = jenv.exception_clear();
        return;
    };
    let Ok(tag_jstr) = jenv.new_string(bcp47) else {
        let _ = jenv.exception_clear();
        return;
    };
    if let Ok(uloc_obj) = jenv
        .call_static_method(
            &uloc_cls,
            jni_str!("forLanguageTag"),
            jni_sig!("(Ljava/lang/String;)Landroid/icu/util/ULocale;"),
            &[JValue::Object(&tag_jstr)],
        )
        .and_then(|v| v.l())
        && !uloc_obj.is_null()
    {
        let _ = jenv.call_static_method(
            &uloc_cls,
            jni_str!("setDefault"),
            jni_sig!("(Landroid/icu/util/ULocale;)V"),
            &[JValue::Object(&uloc_obj)],
        );
    }
    let _ = jenv.exception_clear();
}

fn update_resources_mcc_mnc(
    jenv: &mut Env,
    locale_obj: Option<&JObject>,
    locale_list_obj: Option<&JObject>,
    mcc_mnc: Option<(i32, i32)>,
) {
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
            && let Ok(cfg_obj) = jenv
                .call_method(
                    &sys_res,
                    jni_str!("getConfiguration"),
                    jni_sig!("()Landroid/content/res/Configuration;"),
                    &[],
                )
                .and_then(|v| v.l())
            && !cfg_obj.is_null()
        {
            if let Some(ll) = locale_list_obj {
                let _ = jenv.call_method(
                    &cfg_obj,
                    jni_str!("setLocales"),
                    jni_sig!("(Landroid/os/LocaleList;)V"),
                    &[JValue::Object(ll)],
                );
                let _ = jenv.exception_clear();
            }
            if let Some(loc) = locale_obj {
                let _ = jenv.call_method(
                    &cfg_obj,
                    jni_str!("setLocale"),
                    jni_sig!("(Ljava/util/Locale;)V"),
                    &[JValue::Object(loc)],
                );
                let _ = jenv.exception_clear();
            }
            if let Some((mcc, mnc)) = mcc_mnc {
                let _ = jenv.set_field(&cfg_obj, jni_str!("mcc"), jni_sig!("I"), JValue::Int(mcc));
                let _ = jenv.set_field(&cfg_obj, jni_str!("mnc"), jni_sig!("I"), JValue::Int(mnc));
                let _ = jenv.exception_clear();
            }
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
        let _ = jenv.exception_clear();
    } else {
        let _ = jenv.exception_clear();
    }
}

fn set_java_locale(
    jenv: &mut Env,
    language_tag: &str,
    mcc_mnc: Option<(i32, i32)>,
    update_resources: bool,
) -> Result<(), jni::errors::Error> {
    let bcp47 = language_tag.replace(\x27_\x27, "-");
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
    try_set_ulocale(jenv, &bcp47);

    let mut parts = bcp47.split(\x27-\x27);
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

    let mut locale_list_obj: Option<JObject> = None;
    if let Ok(ll_cls) = jenv.find_class(jni_str!("android/os/LocaleList")) {
        if let Ok(arr) = jenv.new_object_array(1, &locale_cls, &locale_obj)
            && let Ok(ll) = jenv.new_object(
                &ll_cls,
                jni_sig!("([Ljava/util/Locale;)V"),
                &[JValue::Object(&arr)],
            )
        {
            let _ = jenv.call_static_method(
                &ll_cls,
                jni_str!("setDefault"),
                jni_sig!("(Landroid/os/LocaleList;)V"),
                &[JValue::Object(&ll)],
            );
            locale_list_obj = Some(ll);
        }
        let _ = jenv.exception_clear();
    } else {
        let _ = jenv.exception_clear();
    }

    if update_resources {
        update_resources_mcc_mnc(jenv, Some(&locale_obj), locale_list_obj.as_ref(), mcc_mnc);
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
