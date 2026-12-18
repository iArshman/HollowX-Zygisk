// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2025-2026 Seyud
// Modified & extended by Muhammad Arshman <itxarshman@gmail.com>
// HollowX: https://github.com/iArshman/HollowX-Zygisk

#[cfg(target_os = "android")]
mod atexit;
mod binder_hook;
mod browser;
mod companion;
mod config;
mod cow_props;
mod drm;
mod fake;
#[cfg(target_os = "android")]
mod fg_observer;
#[cfg(target_os = "android")]
mod file_logger;
mod locale;
mod native_hook;
mod procmaps;
mod prop_backend;
mod spec;
mod stealth;
mod sys;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};

use companion::{handle_companion_request, spoof_system_props_via_companion};
use config::{Config, field_str};
use fake::fake_build_fields;
use jni::{EnvUnowned, errors::ThrowRuntimeExAndDefault};
use log::{LevelFilter, error, info, warn};
use zygisk_api::{
    ZygiskModule,
    api::{V4, ZygiskApi, v4::ZygiskOption},
    raw::ZygiskRaw,
};

pub(crate) const CONFIG_PATH: &str = "/data/adb/hollowx/config/config.toml";
pub(crate) const SAFE_MODE_PATH: &str = "/data/adb/hollowx/state/safe_mode";
static KEEP_RESIDENT: AtomicBool = AtomicBool::new(false);

pub(crate) fn build_ident() -> String {
    let version = env!("CARGO_PKG_VERSION");
    let hash = option_env!("DF_GIT_HASH").unwrap_or("unknown");
    let built = option_env!("DF_BUILD_EPOCH")
        .and_then(format_epoch_local)
        .unwrap_or_else(|| "unknown".to_string());

    format!("v{version} ({hash}, built {built}) <https://github.com/iArshman/HollowX-Zygisk>")
}

#[cfg(any(target_os = "android", target_os = "linux"))]
fn format_epoch_local(epoch: &str) -> Option<String> {
    let secs = epoch.trim().parse::<i64>().ok()?;
    sys::local_time(secs).map(|tm| sys::format_local_offset(&tm))
}

#[cfg(not(any(target_os = "android", target_os = "linux")))]
fn format_epoch_local(_epoch: &str) -> Option<String> {
    None
}

#[derive(Default)]
struct MyModule;

impl ZygiskModule for MyModule {
    type Api = V4;

    fn on_load(&self, mut api: ZygiskApi<V4>, _env: EnvUnowned) {
        #[cfg(target_os = "android")]
        file_logger::init_buffer_only();
        let _ = companion::send_companion_command(&mut api, &companion::CompanionRequest::Ping);
    }

    fn pre_app_specialize(
        &self,
        mut api: ZygiskApi<V4>,
        mut env: EnvUnowned,
        args: &mut <V4 as ZygiskRaw>::AppSpecializeArgs,
    ) {
        if let Err(err) = self.handle_app_specialize(&mut api, &mut env, args) {
            error!("pre_app_specialize failed: {err:?}");
        }
    }

    fn post_app_specialize(
        &self,
        mut api: ZygiskApi<V4>,
        mut env: EnvUnowned,
        _args: &<V4 as ZygiskRaw>::AppSpecializeArgs,
    ) {
        locale::reapply_in_post_specialize(&mut env);
        browser::reapply_in_post_specialize(&mut env);
        if KEEP_RESIDENT.load(Ordering::Acquire) {
            native_hook::refresh_late_plt_hooks(&mut api);
            stealth::hide_resident_module();
        } else {
            api.set_option(ZygiskOption::DlCloseModuleLibrary);
        }
    }

    fn pre_server_specialize(
        &self,
        mut api: ZygiskApi<V4>,
        _env: EnvUnowned,
        _args: &mut <V4 as ZygiskRaw>::ServerSpecializeArgs,
    ) {
        api.set_option(ZygiskOption::DlCloseModuleLibrary);
    }
}

impl MyModule {
    fn handle_app_specialize(
        &self,
        api: &mut ZygiskApi<V4>,
        env: &mut EnvUnowned,
        args: &mut <V4 as ZygiskRaw>::AppSpecializeArgs,
    ) -> anyhow::Result<()> {
        let result = self.do_handle_app_specialize(api, env, args);

        if let Err(e) = flush_log_buffer_to_companion(api) {
            let _ = e;
        }

        result
    }

    fn do_handle_app_specialize(
        &self,
        api: &mut ZygiskApi<V4>,
        env: &mut EnvUnowned,
        args: &mut <V4 as ZygiskRaw>::AppSpecializeArgs,
    ) -> anyhow::Result<()> {
        // SAFE_MODE_PATH is enforced by the root companion (unprivileged app processes cannot stat /data/adb).
        let (package_name, is_isolated) = Self::extract_process_identity(env, args)?;
        let user_id = Self::extract_android_user_id(args);
        let package_with_user = format!("{package_name}@{user_id}");

        let config = match load_config_for(api, &package_with_user, &package_name) {
            Ok(Some(cfg)) => cfg,
            Ok(None) => {
                api.set_option(ZygiskOption::DlCloseModuleLibrary);
                return Ok(());
            }
            Err(err) => {
                error!("Failed to load config: {err:#}");
                api.set_option(ZygiskOption::DlCloseModuleLibrary);
                return Ok(());
            }
        };

        configure_log_level(config.debug);

        if config.debug {
            info!(
                "Config loaded with {} apps and {} templates (pkg={package_name}, isolated={is_isolated})",
                config.apps.len(),
                config.templates.len()
            );
        }

        if config.debug {
            for key in [package_with_user.as_str(), package_name.as_str()] {
                let claimants = config.conflicting_templates_for_package(key);
                if claimants.len() > 1 {
                    warn!(
                        "Package {key} is claimed by {} templates [{}]; only '{}' takes effect,                          the rest are silently ignored. Assign a package to at most one template.",
                        claimants.len(),
                        claimants.join(", "),
                        claimants[0]
                    );
                }
            }
        }

        let merged = config
            .get_merged_config(&package_with_user)
            .or_else(|| config.get_merged_config(&package_name))
            .or_else(|| config.get_merged_config("*"));

        let Some(merged) = merged else {
            if config.debug {
                info!("App {package_name} (user {user_id}) not in config, unloading module");
            }
            api.set_option(ZygiskOption::DlCloseModuleLibrary);
            return Ok(());
        };

        if merged.force_denylist_unmount {
            api.set_option(ZygiskOption::ForceDenylistUnmount);
            if config.debug {
                info!("Force denylist unmount enabled for {package_name}");
            }
        }

        // ① JNI + Browser + Locale + TimeZone + DRM + BinderProxy + Native Hooks
        fake_build_fields(env, &merged)?;
        locale::apply_locale_and_timezone(env, &merged);
        browser::apply_browser_spoof(env, &merged);

        if let Some(level) = merged.drm_security_level.as_deref()
            && !level.trim().is_empty()
        {
            let drm_seed = merged
                .effective_android_id()
                .or_else(|| field_str(&merged.serial).map(str::to_string))
                .unwrap_or_else(|| package_name.clone());
            if drm::install_drm_hook(api, env, level.trim(), &drm_seed) {
                KEEP_RESIDENT.store(true, Ordering::Release);
            }
        }

        if binder_hook::install_binder_hook(api, env, &merged) {
            KEEP_RESIDENT.store(true, Ordering::Release);
        }

        if native_hook::install_native_hooks(api, env, &merged) {
            KEEP_RESIDENT.store(true, Ordering::Release);
        }

        if config.debug {
            info!("Build fields faked successfully");
        }

        // ①-bis Unmap matched /proc/self/maps prop regions (anti-detection)
        if !merged.hide_maps.is_empty() {
            cow_props::unmap_prop_areas(&merged.hide_maps);
        }

        // ② Per-process COW property spoofing (+ companion resetprop only for main process)
        let (prop_map, explicit_props) = Config::build_merged_property_map_with_explicit(&merged);
        if config.debug {
            info!(
                "Property map: {} entries ({} explicit custom_props)",
                prop_map.len(),
                explicit_props.len()
            );
        }

        if merged.companion_resetprop && !is_isolated {
            let _ = cow_props::apply_cow_spoof(&prop_map, &explicit_props);

            let delete_props = Config::build_delete_props_list(&merged);
            if !prop_map.is_empty() || !delete_props.is_empty() || merged.dpi.is_some() {
                if let Err(e) = spoof_system_props_via_companion(
                    api,
                    &prop_map,
                    &explicit_props,
                    &delete_props,
                    &package_name,
                    merged.dpi,
                    config.debug,
                ) {
                    error!("Companion resetprop (full) failed: {e:?}");
                } else if config.debug {
                    info!(
                        "Companion resetprop (full): {} set + {} delete for {package_name}",
                        prop_map.len(),
                        delete_props.len()
                    );
                }
            }
        } else {
            let unfound_props = match cow_props::apply_cow_spoof(&prop_map, &explicit_props) {
                Ok(unfound) => unfound,
                Err(e) => {
                    error!("COW spoof failed: {e:?}");
                    Vec::new()
                }
            };

            if !is_isolated {
                for (key, value) in &unfound_props {
                    warn!(
                        "Strict COW cannot apply '{key}' ({} bytes) for {package_name};                          enable companion_resetprop for global fallback",
                        value.len()
                    );
                }

                let delete_props = Config::build_delete_props_list(&merged);
                for key in &delete_props {
                    warn!(
                        "Strict COW cannot delete '{key}' for {package_name};                          enable companion_resetprop to use __DELETE__"
                    );
                }

                if merged.dpi.is_some() {
                    let empty: HashMap<String, String> = HashMap::new();
                    let no_explicit: HashSet<String> = HashSet::new();
                    if let Err(e) = spoof_system_props_via_companion(
                        api,
                        &empty,
                        &no_explicit,
                        &[],
                        &package_name,
                        merged.dpi,
                        config.debug,
                    ) {
                        error!("Companion dpi failed: {e:?}");
                    } else if config.debug {
                        info!("Companion dpi applied for {package_name}");
                    }
                }
            }
        }

        // ②-bis Unreadable-context property synthesis
        if let Err(e) =
            cow_props::apply_unreadable_ctx_synth(&prop_map, &explicit_props, &merged.hide_maps)
        {
            warn!("Unreadable-context property synth failed: {e:#}");
        }

        // ③ DlClose only if no hooks remain resident
        if !KEEP_RESIDENT.load(Ordering::Acquire) {
            api.set_option(ZygiskOption::DlCloseModuleLibrary);
        }
        Ok(())
    }

    fn extract_android_user_id(args: &<V4 as ZygiskRaw>::AppSpecializeArgs) -> u32 {
        const AID_USER_OFFSET: u32 = 100_000;
        let uid = *args.uid;
        if uid <= 0 {
            return 0;
        }
        (uid as u32) / AID_USER_OFFSET
    }

    fn extract_process_identity(
        env: &mut EnvUnowned,
        args: &<V4 as ZygiskRaw>::AppSpecializeArgs,
    ) -> anyhow::Result<(String, bool)> {
        let mut is_isolated = false;
        let pkg: String = env
            .with_env(|_jenv| -> Result<String, jni::errors::Error> {
                let app_data_dir = args.app_data_dir.to_string();
                let nice_name = args.nice_name.to_string();

                if app_data_dir.is_empty()
                    || nice_name.contains(":sandboxed_process")
                    || nice_name.contains(":privileged_process")
                {
                    is_isolated = true;
                }

                if let Some(package) = app_data_dir.rsplit('/').next()
                    && !package.is_empty()
                {
                    return Ok(package.to_string());
                }

                let mut proc_pkg = nice_name;
                if let Some(idx) = proc_pkg.find(':') {
                    proc_pkg.truncate(idx);
                }
                Ok(proc_pkg)
            })
            .resolve::<ThrowRuntimeExAndDefault>();
        Ok((pkg, is_isolated))
    }
}

fn load_config_for(
    api: &mut ZygiskApi<V4>,
    package_with_user: &str,
    package: &str,
) -> anyhow::Result<Option<Config>> {
    let request = companion::CompanionRequest::GetSpec(companion::SpecRequest {
        keys: vec![package_with_user.to_string(), package.to_string()],
    });
    let response = companion::send_companion_command(api, &request)?;
    if response.status != 0 {
        return Ok(None);
    }
    let Some(text) = response.spec else {
        return Ok(None);
    };
    Ok(Some(Config::from_toml(&text)?))
}

fn configure_log_level(debug_enabled: bool) {
    let level = if debug_enabled {
        LevelFilter::Info
    } else {
        LevelFilter::Off
    };
    log::set_max_level(level);
}

fn flush_log_buffer_to_companion(api: &mut ZygiskApi<V4>) -> anyhow::Result<()> {
    let lines = file_logger::drain_lines();
    if lines.is_empty() {
        return Ok(());
    }

    let request = companion::CompanionRequest::WriteLog(companion::WriteLogRequest { lines });
    let response = companion::send_companion_command(api, &request)?;
    if response.status != 0 {
        anyhow::bail!(
            response
                .message
                .unwrap_or_else(|| "companion write log failed".to_string())
        );
    }
    Ok(())
}

zygisk_api::register_module!(MyModule);
zygisk_api::register_companion!(handle_companion_request);
