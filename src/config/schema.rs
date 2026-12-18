// SPDX-License-Identifier: GPL-3.0-or-later
//! HollowX config.toml serde schema, global profile, and per-app template resolution.

use std::collections::HashMap;

use anyhow::Result;
use indexmap::IndexMap;
use serde::Deserialize;

use super::fields::NumberSetting;

/// Global device spoofing profile (applied to all non-excluded apps; per-app overrides take precedence)
#[derive(Debug, Clone, Default, Deserialize)]
pub struct GlobalConfig {
    /// Enable global spoofing alongside per-app overrides (false = per-app only mode)
    #[serde(default)]
    pub enabled: bool,
    /// Optional template name from `[templates.*]` used as the global base profile
    #[serde(default)]
    pub template: Option<String>,
    /// Packages explicitly excluded from global spoofing (e.g. banking/system apps)
    #[serde(default)]
    pub exclude_packages: Vec<String>,
    #[serde(default)]
    pub manufacturer: Option<String>,
    #[serde(default)]
    pub brand: Option<String>,
    #[serde(default)]
    pub marketname: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub device: Option<String>,
    #[serde(default)]
    pub product: Option<String>,
    #[serde(default)]
    pub hardware: Option<String>,
    #[serde(default)]
    pub board: Option<String>,
    #[serde(default)]
    pub soc_model: Option<String>,
    #[serde(default)]
    pub soc_platform: Option<String>,
    #[serde(default)]
    pub fingerprint: Option<String>,
    #[serde(default)]
    pub vendor_fingerprint: Option<String>,
    #[serde(default)]
    pub build_id: Option<String>,
    #[serde(default)]
    pub display_id: Option<String>,
    #[serde(default)]
    pub incremental: Option<String>,
    #[serde(default)]
    pub security_patch: Option<String>,
    #[serde(default)]
    pub serial: Option<String>,
    #[serde(default)]
    pub characteristics: Option<String>,
    #[serde(default)]
    pub android_version: Option<String>,
    #[serde(default)]
    pub sdk_int: Option<NumberSetting>,
    #[serde(default)]
    pub first_api_level: Option<u32>,
    #[serde(default)]
    pub drm_security_level: Option<String>,
    #[serde(default)]
    pub dpi: Option<u32>,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub hide_vpn: Option<bool>,
    #[serde(default)]
    pub hide_adb: Option<bool>,
    #[serde(default)]
    pub spoof_installer: Option<String>,
    #[serde(default)]
    pub browser_spoof: Option<bool>,
    #[serde(default)]
    pub gpu_vendor: Option<String>,
    #[serde(default)]
    pub gpu_renderer: Option<String>,
    #[serde(default)]
    pub android_id: Option<String>,
    #[serde(default)]
    pub ram_gb: Option<u32>,
    #[serde(default)]
    pub storage_gb: Option<u32>,
    #[serde(default)]
    pub battery_mah: Option<u32>,
    #[serde(default)]
    pub vulkan_vendor_id: Option<String>,
    #[serde(default)]
    pub vulkan_device_id: Option<String>,
    #[serde(default)]
    pub gl_version: Option<String>,
    #[serde(default)]
    pub boot_id: Option<String>,
    #[serde(default)]
    pub uptime_secs: Option<u64>,
    #[serde(default)]
    pub wifi_mac: Option<String>,
    #[serde(default)]
    pub location_lat: Option<f64>,
    #[serde(default)]
    pub location_lon: Option<f64>,
    #[serde(default)]
    pub custom_props: Option<HashMap<String, String>>,
    #[serde(default)]
    pub force_denylist_unmount: Option<bool>,
    #[serde(default)]
    pub hide_maps: Option<Vec<String>>,
    #[serde(default)]
    pub companion_resetprop: Option<bool>,
}

/// Reusable device profile template
#[derive(Debug, Clone, Deserialize)]
pub struct DeviceTemplate {
    /// Target packages using this template
    #[serde(default)]
    pub packages: Vec<String>,
    #[serde(default)]
    pub manufacturer: Option<String>,
    #[serde(default)]
    pub brand: Option<String>,
    #[serde(default)]
    pub marketname: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub device: Option<String>,
    #[serde(default)]
    pub product: Option<String>,
    #[serde(default)]
    pub hardware: Option<String>,
    #[serde(default)]
    pub board: Option<String>,
    #[serde(default)]
    pub soc_model: Option<String>,
    #[serde(default)]
    pub soc_platform: Option<String>,
    #[serde(default)]
    pub fingerprint: Option<String>,
    #[serde(default)]
    pub vendor_fingerprint: Option<String>,
    #[serde(default)]
    pub build_id: Option<String>,
    #[serde(default)]
    pub display_id: Option<String>,
    #[serde(default)]
    pub incremental: Option<String>,
    #[serde(default)]
    pub security_patch: Option<String>,
    #[serde(default)]
    pub serial: Option<String>,
    #[serde(default)]
    pub characteristics: Option<String>,
    #[serde(default)]
    pub android_version: Option<String>,
    #[serde(default)]
    pub sdk_int: Option<NumberSetting>,
    #[serde(default)]
    pub first_api_level: Option<u32>,
    #[serde(default)]
    pub drm_security_level: Option<String>,
    #[serde(default)]
    pub dpi: Option<u32>,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub hide_vpn: Option<bool>,
    #[serde(default)]
    pub hide_adb: Option<bool>,
    #[serde(default)]
    pub spoof_installer: Option<String>,
    #[serde(default)]
    pub browser_spoof: Option<bool>,
    #[serde(default)]
    pub gpu_vendor: Option<String>,
    #[serde(default)]
    pub gpu_renderer: Option<String>,
    #[serde(default)]
    pub android_id: Option<String>,
    #[serde(default)]
    pub ram_gb: Option<u32>,
    #[serde(default)]
    pub storage_gb: Option<u32>,
    #[serde(default)]
    pub battery_mah: Option<u32>,
    #[serde(default)]
    pub vulkan_vendor_id: Option<String>,
    #[serde(default)]
    pub vulkan_device_id: Option<String>,
    #[serde(default)]
    pub gl_version: Option<String>,
    #[serde(default)]
    pub boot_id: Option<String>,
    #[serde(default)]
    pub uptime_secs: Option<u64>,
    #[serde(default)]
    pub wifi_mac: Option<String>,
    #[serde(default)]
    pub location_lat: Option<f64>,
    #[serde(default)]
    pub location_lon: Option<f64>,
    #[serde(default)]
    pub custom_props: Option<HashMap<String, String>>,
    #[serde(default)]
    pub force_denylist_unmount: Option<bool>,
    #[serde(default)]
    pub hide_maps: Option<Vec<String>>,
    #[serde(default)]
    pub companion_resetprop: Option<bool>,
}

/// Per-app direct spoofing configuration (highest precedence)
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub package: String,
    #[serde(default)]
    pub manufacturer: Option<String>,
    #[serde(default)]
    pub brand: Option<String>,
    #[serde(default)]
    pub marketname: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub device: Option<String>,
    #[serde(default)]
    pub product: Option<String>,
    #[serde(default)]
    pub hardware: Option<String>,
    #[serde(default)]
    pub board: Option<String>,
    #[serde(default)]
    pub soc_model: Option<String>,
    #[serde(default)]
    pub soc_platform: Option<String>,
    #[serde(default)]
    pub fingerprint: Option<String>,
    #[serde(default)]
    pub vendor_fingerprint: Option<String>,
    #[serde(default)]
    pub build_id: Option<String>,
    #[serde(default)]
    pub display_id: Option<String>,
    #[serde(default)]
    pub incremental: Option<String>,
    #[serde(default)]
    pub security_patch: Option<String>,
    #[serde(default)]
    pub serial: Option<String>,
    #[serde(default)]
    pub characteristics: Option<String>,
    #[serde(default)]
    pub android_version: Option<String>,
    #[serde(default)]
    pub sdk_int: Option<NumberSetting>,
    #[serde(default)]
    pub first_api_level: Option<u32>,
    #[serde(default)]
    pub drm_security_level: Option<String>,
    #[serde(default)]
    pub dpi: Option<u32>,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub hide_vpn: Option<bool>,
    #[serde(default)]
    pub hide_adb: Option<bool>,
    #[serde(default)]
    pub spoof_installer: Option<String>,
    #[serde(default)]
    pub browser_spoof: Option<bool>,
    #[serde(default)]
    pub gpu_vendor: Option<String>,
    #[serde(default)]
    pub gpu_renderer: Option<String>,
    #[serde(default)]
    pub android_id: Option<String>,
    #[serde(default)]
    pub ram_gb: Option<u32>,
    #[serde(default)]
    pub storage_gb: Option<u32>,
    #[serde(default)]
    pub battery_mah: Option<u32>,
    #[serde(default)]
    pub vulkan_vendor_id: Option<String>,
    #[serde(default)]
    pub vulkan_device_id: Option<String>,
    #[serde(default)]
    pub gl_version: Option<String>,
    #[serde(default)]
    pub boot_id: Option<String>,
    #[serde(default)]
    pub uptime_secs: Option<u64>,
    #[serde(default)]
    pub wifi_mac: Option<String>,
    #[serde(default)]
    pub location_lat: Option<f64>,
    #[serde(default)]
    pub location_lon: Option<f64>,
    #[serde(default)]
    pub custom_props: Option<HashMap<String, String>>,
    #[serde(default)]
    pub force_denylist_unmount: Option<bool>,
    #[serde(default)]
    pub hide_maps: Option<Vec<String>>,
    #[serde(default)]
    pub companion_resetprop: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub default_force_denylist_unmount: bool,
    #[serde(default)]
    pub debug: bool,
    // Read from config.toml by module/common/stealth.sh; kept in schema for TOML validation.
    #[allow(dead_code)]
    #[serde(default)]
    pub stealth_boot_state: bool,
    #[allow(dead_code)]
    #[serde(default)]
    pub stealth_selinux: bool,
    #[serde(default)]
    pub stealth_adb_usb: bool,
    #[allow(dead_code)]
    #[serde(default)]
    pub stealth_anti_emulator: bool,
    /// Optional global device profile applied alongside per-app rules
    #[serde(default)]
    pub global: Option<GlobalConfig>,
    /// Named device profiles in declaration order
    #[serde(default)]
    pub templates: IndexMap<String, DeviceTemplate>,
    /// Per-app direct configurations
    #[serde(default)]
    pub apps: Vec<AppConfig>,
    #[serde(default)]
    pub default_hide_maps: Vec<String>,
}

impl Config {
    pub fn from_toml(content: &str) -> Result<Self> {
        Ok(toml::from_str(content)?)
    }

    pub fn get_app_config(&self, package_name: &str) -> Option<&AppConfig> {
        self.apps.iter().find(|app| app.package == package_name)
    }

    pub fn find_template_for_package(&self, package_name: &str) -> Option<&DeviceTemplate> {
        self.templates
            .iter()
            .find(|(_, template)| template.packages.iter().any(|pkg| pkg == package_name))
            .map(|(_, template)| template)
    }

    pub fn conflicting_templates_for_package(&self, package_name: &str) -> Vec<&str> {
        self.templates
            .iter()
            .filter(|(_, template)| template.packages.iter().any(|pkg| pkg == package_name))
            .map(|(name, _)| name.as_str())
            .collect()
    }

    pub fn global_excluded_packages(&self) -> &[String] {
        match &self.global {
            Some(global) if global.enabled => &global.exclude_packages,
            _ => &[],
        }
    }
}
