// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2025-2026 Seyud
// Device Faker: https://github.com/Seyud/device_faker

//! 合并后的应用配置：模板/直配合并 + 指纹补全。

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use super::{
    fields::{NumberSetting, field_str, fill_profile_default, has_profile_value, valid_dpi},
    fingerprint::FingerprintParts,
    schema::{AppConfig, Config, DeviceTemplate, GlobalConfig},
};

/// 机型字段的来源：`[[apps]]` 直配（[`AppConfig`]）或 `[templates.*]` 模板（[`DeviceTemplate`]）。
///
/// 两者在 [`super::schema`] 里是各自独立的结构体——机型字段各声明一遍，**没有用
/// `serde(flatten)` 合并声明**：`flatten` 会让 serde 改走基于 `String` 分配的通用反序列化
/// 路径（没法用编译期生成的已知字段名匹配），而这份 TOML 每次 app 启动都要解析一遍；
/// 同时还会丢失精确到行列号的解析报错。本 trait 只把「按来源取字段」收敛成一处，
/// 合并逻辑只写一遍；字段全部按引用取出、随即克隆进 [`MergedAppConfig`]，没有中间副本。
///
/// 新增机型字段时要同步三处：两个结构体的字段、下面的 [`Profile`] 与两个
/// `profile()` 实现、以及 [`Config::merge_profile`]。任何一处漏写都编译不过。
trait ProfileSource {
    /// 逐字段的引用，字段名与 [`MergedAppConfig`] 一一对应。
    fn profile(&self) -> Profile<'_>;
}

/// 见 [`ProfileSource::profile`]：来源结构体里机型字段的借用视图。
struct Profile<'a> {
    manufacturer: &'a Option<String>,
    brand: &'a Option<String>,
    marketname: &'a Option<String>,
    model: &'a Option<String>,
    name: &'a Option<String>,
    device: &'a Option<String>,
    product: &'a Option<String>,
    hardware: &'a Option<String>,
    board: &'a Option<String>,
    soc_model: &'a Option<String>,
    soc_platform: &'a Option<String>,
    fingerprint: &'a Option<String>,
    vendor_fingerprint: &'a Option<String>,
    build_id: &'a Option<String>,
    display_id: &'a Option<String>,
    incremental: &'a Option<String>,
    security_patch: &'a Option<String>,
    serial: &'a Option<String>,
    characteristics: &'a Option<String>,
    android_version: &'a Option<String>,
    sdk_int: Option<NumberSetting>,
    first_api_level: Option<u32>,
    drm_security_level: &'a Option<String>,
    dpi: Option<u32>,
    locale: &'a Option<String>,
    timezone: &'a Option<String>,
    hide_vpn: Option<bool>,
    hide_adb: Option<bool>,
    spoof_installer: &'a Option<String>,
    browser_spoof: Option<bool>,
    gpu_vendor: &'a Option<String>,
    gpu_renderer: &'a Option<String>,
    android_id: &'a Option<String>,
    ram_gb: Option<u32>,
    storage_gb: Option<u32>,
    battery_mah: Option<u32>,
    vulkan_vendor_id: &'a Option<String>,
    vulkan_device_id: &'a Option<String>,
    gl_version: &'a Option<String>,
    boot_id: &'a Option<String>,
    uptime_secs: Option<u64>,
    wifi_mac: &'a Option<String>,
    location_lat: Option<f64>,
    location_lon: Option<f64>,
    custom_props: &'a Option<HashMap<String, String>>,
    force_denylist_unmount: Option<bool>,
    hide_maps: Option<&'a Vec<String>>,
    companion_resetprop: Option<bool>,
}

macro_rules! impl_profile_source {
    ($ty:ident, [$($extra:ident),*]) => {
        impl ProfileSource for $ty {
            fn profile(&self) -> Profile<'_> {
                // 解构 `&Self`：机型字段按引用绑定；来源特有的字段（如模板的
                // `packages`）在这里显式丢弃——结构体将来新增字段而这里没列出，
                // 解构即编译错误，不会悄悄漏掉。
                let Self {
                    $($extra: _,)*
                    manufacturer,
                    brand,
                    marketname,
                    model,
                    name,
                    device,
                    product,
                    hardware,
                    board,
                    soc_model,
                    soc_platform,
                    fingerprint,
                    vendor_fingerprint,
                    build_id,
                    display_id,
                    incremental,
                    security_patch,
                    serial,
                    characteristics,
                    android_version,
                    sdk_int,
                    first_api_level,
                    drm_security_level,
                    dpi,
                    locale,
                    timezone,
                    hide_vpn,
                    hide_adb,
                    spoof_installer,
                    browser_spoof,
                    gpu_vendor,
                    gpu_renderer,
                    android_id,
                    ram_gb,
                    storage_gb,
                    battery_mah,
                    vulkan_vendor_id,
                    vulkan_device_id,
                    gl_version,
                    boot_id,
                    uptime_secs,
                    wifi_mac,
                    location_lat,
                    location_lon,
                    custom_props,
                    force_denylist_unmount,
                    hide_maps,
                    companion_resetprop,
                } = self;
                Profile {
                    manufacturer,
                    brand,
                    marketname,
                    model,
                    name,
                    device,
                    product,
                    hardware,
                    board,
                    soc_model,
                    soc_platform,
                    fingerprint,
                    vendor_fingerprint,
                    build_id,
                    display_id,
                    incremental,
                    security_patch,
                    serial,
                    characteristics,
                    android_version,
                    sdk_int: *sdk_int,
                    first_api_level: *first_api_level,
                    drm_security_level,
                    dpi: *dpi,
                    locale,
                    timezone,
                    hide_vpn: *hide_vpn,
                    hide_adb: *hide_adb,
                    spoof_installer,
                    browser_spoof: *browser_spoof,
                    gpu_vendor,
                    gpu_renderer,
                    android_id,
                    ram_gb: *ram_gb,
                    storage_gb: *storage_gb,
                    battery_mah: *battery_mah,
                    vulkan_vendor_id,
                    vulkan_device_id,
                    gl_version,
                    boot_id,
                    uptime_secs: *uptime_secs,
                    wifi_mac,
                    location_lat: *location_lat,
                    location_lon: *location_lon,
                    custom_props,
                    force_denylist_unmount: *force_denylist_unmount,
                    hide_maps: hide_maps.as_ref(),
                    companion_resetprop: *companion_resetprop,
                }
            }
        }
    };
}

// AppConfig 没有来源特有字段；DeviceTemplate 多一个 `packages`。
impl_profile_source!(AppConfig, [package]);
impl_profile_source!(DeviceTemplate, [packages]);
impl_profile_source!(GlobalConfig, [enabled, template, exclude_packages]);

impl Config {
    /// Resolve effective config for a package: direct per-app config first, then assigned template.
    pub fn get_merged_config(&self, package_name: &str) -> Option<MergedAppConfig> {
        if let Some(app) = self.get_app_config(package_name) {
            return Some(self.merge_profile_for(app.profile(), Some(package_name)));
        }
        let template = self.find_template_for_package(package_name)?;
        Some(self.merge_profile_for(template.profile(), Some(package_name)))
    }

    /// Resolve the active global profile when `[global] enabled = true`.
    /// Supports referencing a named template plus inline field/custom_props overrides.
    pub fn get_global_merged_config(&self) -> Option<MergedAppConfig> {
        let global = self.global.as_ref()?;
        if !global.enabled {
            return None;
        }
        let merged = if let Some(tpl_name) = global.template.as_deref()
            && let Some(template) = self.templates.get(tpl_name)
        {
            let mut base = self.build_raw_merged(template.profile());
            base.apply_profile_overlay(global.profile());
            base.complete_device_profile_for(Some("global"));
            base
        } else {
            self.merge_profile_for(global.profile(), Some("global"))
        };
        if !merged.has_any_spoof_field() {
            return None;
        }
        Some(merged)
    }

    fn build_raw_merged(&self, p: Profile<'_>) -> MergedAppConfig {
        MergedAppConfig {
            manufacturer: p.manufacturer.clone(),
            brand: p.brand.clone(),
            marketname: p.marketname.clone(),
            model: p.model.clone(),
            name: p.name.clone(),
            device: p.device.clone(),
            product: p.product.clone(),
            hardware: p.hardware.clone(),
            board: p.board.clone(),
            soc_model: p.soc_model.clone(),
            soc_platform: p.soc_platform.clone(),
            fingerprint: p.fingerprint.clone(),
            vendor_fingerprint: p.vendor_fingerprint.clone(),
            build_id: p.build_id.clone(),
            display_id: p.display_id.clone(),
            incremental: p.incremental.clone(),
            security_patch: p.security_patch.clone(),
            serial: p.serial.clone(),
            characteristics: p.characteristics.clone(),
            android_version: p.android_version.clone(),
            sdk_int: p.sdk_int,
            first_api_level: p.first_api_level,
            drm_security_level: p.drm_security_level.clone(),
            dpi: valid_dpi(p.dpi),
            locale: p.locale.clone(),
            timezone: p.timezone.clone(),
            hide_vpn: p.hide_vpn.unwrap_or(false),
            hide_adb: p.hide_adb.unwrap_or(self.stealth_adb_usb),
            spoof_installer: p.spoof_installer.clone(),
            browser_spoof: p.browser_spoof.unwrap_or(false),
            gpu_vendor: p.gpu_vendor.clone(),
            gpu_renderer: p.gpu_renderer.clone(),
            android_id: p.android_id.clone(),
            ram_gb: p.ram_gb,
            storage_gb: p.storage_gb,
            battery_mah: p.battery_mah,
            vulkan_vendor_id: p.vulkan_vendor_id.clone(),
            vulkan_device_id: p.vulkan_device_id.clone(),
            gl_version: p.gl_version.clone(),
            boot_id: p.boot_id.clone(),
            uptime_secs: p.uptime_secs,
            wifi_mac: p.wifi_mac.clone(),
            location_lat: p.location_lat,
            location_lon: p.location_lon,
            custom_props: p.custom_props.clone(),
            force_denylist_unmount: p
                .force_denylist_unmount
                .unwrap_or(self.default_force_denylist_unmount),
            hide_maps: p
                .hide_maps
                .cloned()
                .unwrap_or_else(|| self.default_hide_maps.clone()),
            companion_resetprop: p.companion_resetprop.unwrap_or(false),
            derived_props: HashSet::new(),
        }
    }

    fn merge_profile_for(&self, p: Profile<'_>, package_seed: Option<&str>) -> MergedAppConfig {
        let mut merged = self.build_raw_merged(p);
        merged.complete_device_profile_for(package_seed);
        merged
    }
}

/// 合并后的应用配置（模板 + 直接配置）
#[derive(Debug, Clone)]
pub struct MergedAppConfig {
    pub manufacturer: Option<String>,
    pub brand: Option<String>,
    pub marketname: Option<String>,
    pub model: Option<String>,
    pub name: Option<String>,
    pub device: Option<String>,
    pub product: Option<String>,
    pub hardware: Option<String>,
    pub board: Option<String>,
    pub soc_model: Option<String>,
    pub soc_platform: Option<String>,
    pub fingerprint: Option<String>,
    pub vendor_fingerprint: Option<String>,
    pub build_id: Option<String>,
    /// 系统版本号 → Build.DISPLAY + ro.build.display.id
    pub display_id: Option<String>,
    /// 构建增量号 → Build.VERSION.INCREMENTAL + ro.build.version.incremental 族
    pub incremental: Option<String>,
    /// 安全补丁日期 → Build.VERSION.SECURITY_PATCH + ro.build.version.security_patch 族
    pub security_patch: Option<String>,
    pub serial: Option<String>,
    pub characteristics: Option<String>,
    pub android_version: Option<String>,
    pub sdk_int: Option<NumberSetting>,
    pub first_api_level: Option<u32>,
    pub drm_security_level: Option<String>,
    /// 最终显示密度覆盖值，超出 120–640 的配置会被忽略
    pub dpi: Option<u32>,
    pub locale: Option<String>,
    pub timezone: Option<String>,
    pub hide_vpn: bool,
    pub hide_adb: bool,
    pub spoof_installer: Option<String>,
    pub browser_spoof: bool,
    pub gpu_vendor: Option<String>,
    pub gpu_renderer: Option<String>,
    pub android_id: Option<String>,
    pub ram_gb: Option<u32>,
    pub storage_gb: Option<u32>,
    pub battery_mah: Option<u32>,
    pub vulkan_vendor_id: Option<String>,
    pub vulkan_device_id: Option<String>,
    pub gl_version: Option<String>,
    pub boot_id: Option<String>,
    pub uptime_secs: Option<u64>,
    pub wifi_mac: Option<String>,
    pub location_lat: Option<f64>,
    pub location_lon: Option<f64>,
    pub custom_props: Option<HashMap<String, String>>,
    pub force_denylist_unmount: bool,
    /// 要从 /proc/self/maps 中清除的属性映射模式列表
    pub hide_maps: Vec<String>,
    /// 是否跳过 COW，所有属性走 companion resetprop（默认 false）
    pub companion_resetprop: bool,
    /// 模块**自行注入** `custom_props` 的派生键（目前只有指纹解析出的
    /// `ro.build.type` / `ro.build.tags`，见 `complete_device_profile`）。
    /// 这些键不算「用户显式写出」，因此**不享受** patch-only 门控豁免
    /// （见 `build_merged_property_map_with_explicit` 的 `explicit` 集合）。
    pub derived_props: HashSet<String>,
}

impl MergedAppConfig {
    fn apply_profile_overlay(&mut self, p: Profile<'_>) {
        if p.manufacturer.is_some() {
            self.manufacturer = p.manufacturer.clone();
        }
        if p.brand.is_some() {
            self.brand = p.brand.clone();
        }
        if p.marketname.is_some() {
            self.marketname = p.marketname.clone();
        }
        if p.model.is_some() {
            self.model = p.model.clone();
        }
        if p.name.is_some() {
            self.name = p.name.clone();
        }
        if p.device.is_some() {
            self.device = p.device.clone();
        }
        if p.product.is_some() {
            self.product = p.product.clone();
        }
        if p.hardware.is_some() {
            self.hardware = p.hardware.clone();
        }
        if p.board.is_some() {
            self.board = p.board.clone();
        }
        if p.soc_model.is_some() {
            self.soc_model = p.soc_model.clone();
        }
        if p.soc_platform.is_some() {
            self.soc_platform = p.soc_platform.clone();
        }
        if p.fingerprint.is_some() {
            self.fingerprint = p.fingerprint.clone();
        }
        if p.vendor_fingerprint.is_some() {
            self.vendor_fingerprint = p.vendor_fingerprint.clone();
        }
        if p.build_id.is_some() {
            self.build_id = p.build_id.clone();
        }
        if p.display_id.is_some() {
            self.display_id = p.display_id.clone();
        }
        if p.incremental.is_some() {
            self.incremental = p.incremental.clone();
        }
        if p.security_patch.is_some() {
            self.security_patch = p.security_patch.clone();
        }
        if p.serial.is_some() {
            self.serial = p.serial.clone();
        }
        if p.characteristics.is_some() {
            self.characteristics = p.characteristics.clone();
        }
        if p.android_version.is_some() {
            self.android_version = p.android_version.clone();
        }
        if p.sdk_int.is_some() {
            self.sdk_int = p.sdk_int;
        }
        if p.first_api_level.is_some() {
            self.first_api_level = p.first_api_level;
        }
        if p.drm_security_level.is_some() {
            self.drm_security_level = p.drm_security_level.clone();
        }
        if let Some(dpi) = valid_dpi(p.dpi) {
            self.dpi = Some(dpi);
        }
        if p.locale.is_some() {
            self.locale = p.locale.clone();
        }
        if p.timezone.is_some() {
            self.timezone = p.timezone.clone();
        }
        if let Some(hv) = p.hide_vpn {
            self.hide_vpn = hv;
        }
        if let Some(ha) = p.hide_adb {
            self.hide_adb = ha;
        }
        if p.spoof_installer.is_some() {
            self.spoof_installer = p.spoof_installer.clone();
        }
        if let Some(bs) = p.browser_spoof {
            self.browser_spoof = bs;
        }
        if p.gpu_vendor.is_some() {
            self.gpu_vendor = p.gpu_vendor.clone();
        }
        if p.gpu_renderer.is_some() {
            self.gpu_renderer = p.gpu_renderer.clone();
        }
        if p.android_id.is_some() {
            self.android_id = p.android_id.clone();
        }
        if p.ram_gb.is_some() {
            self.ram_gb = p.ram_gb;
        }
        if p.storage_gb.is_some() {
            self.storage_gb = p.storage_gb;
        }
        if p.battery_mah.is_some() {
            self.battery_mah = p.battery_mah;
        }
        if p.vulkan_vendor_id.is_some() {
            self.vulkan_vendor_id = p.vulkan_vendor_id.clone();
        }
        if p.vulkan_device_id.is_some() {
            self.vulkan_device_id = p.vulkan_device_id.clone();
        }
        if p.gl_version.is_some() {
            self.gl_version = p.gl_version.clone();
        }
        if p.boot_id.is_some() {
            self.boot_id = p.boot_id.clone();
        }
        if p.uptime_secs.is_some() {
            self.uptime_secs = p.uptime_secs;
        }
        if p.wifi_mac.is_some() {
            self.wifi_mac = p.wifi_mac.clone();
        }
        if p.location_lat.is_some() {
            self.location_lat = p.location_lat;
        }
        if p.location_lon.is_some() {
            self.location_lon = p.location_lon;
        }
        if let Some(force) = p.force_denylist_unmount {
            self.force_denylist_unmount = force;
        }
        if let Some(hide_maps) = p.hide_maps {
            self.hide_maps = hide_maps.clone();
        }
        if let Some(cr) = p.companion_resetprop {
            self.companion_resetprop = cr;
        }
        if let Some(extra_props) = p.custom_props {
            let props = self.custom_props.get_or_insert_with(HashMap::new);
            for (k, v) in extra_props {
                props.insert(k.clone(), v.clone());
            }
        }
    }

    fn has_any_spoof_field(&self) -> bool {
        self.manufacturer.is_some()
            || self.brand.is_some()
            || self.marketname.is_some()
            || self.model.is_some()
            || self.name.is_some()
            || self.device.is_some()
            || self.product.is_some()
            || self.hardware.is_some()
            || self.board.is_some()
            || self.soc_model.is_some()
            || self.soc_platform.is_some()
            || self.fingerprint.is_some()
            || self.vendor_fingerprint.is_some()
            || self.build_id.is_some()
            || self.display_id.is_some()
            || self.incremental.is_some()
            || self.security_patch.is_some()
            || self.serial.is_some()
            || self.characteristics.is_some()
            || self.android_version.is_some()
            || self.sdk_int.is_some()
            || self.first_api_level.is_some()
            || self.drm_security_level.is_some()
            || self.dpi.is_some()
            || self.locale.is_some()
            || self.timezone.is_some()
            || self.hide_vpn
            || self.hide_adb
            || self.spoof_installer.is_some()
            || self.browser_spoof
            || self.gpu_vendor.is_some()
            || self.gpu_renderer.is_some()
            || self.android_id.is_some()
            || self.ram_gb.is_some()
            || self.storage_gb.is_some()
            || self.battery_mah.is_some()
            || self.vulkan_vendor_id.is_some()
            || self.vulkan_device_id.is_some()
            || self.gl_version.is_some()
            || self.boot_id.is_some()
            || self.uptime_secs.is_some()
            || self.wifi_mac.is_some()
            || (self.location_lat.is_some() && self.location_lon.is_some())
            || self.custom_props.as_ref().is_some_and(|m| !m.is_empty())
    }

    /// 用构建指纹补齐未显式填写的标准字段，并同步指纹内携带的构建信息。
    ///
    /// 显式模板字段始终优先；指纹只负责补空，不会覆盖用户主动设置的
    /// 品牌、设备代号等。指纹携带的 incremental/type/tags 以 custom_props
    /// 条目形式补入（不覆盖用户显式配置），随后按属性族展开生效。
    fn complete_device_profile_for(&mut self, package_seed: Option<&str>) {
        self.resolve_tokens_for(package_seed);
        if let Some(NumberSetting::Value(target_sdk)) = self.sdk_int
            && let Some(real_sdk) = real_framework_sdk()
            && target_sdk > real_sdk
        {
            log::warn!(
                "Clamping spoofed sdk_int {} down to host framework SDK {} to prevent softloop",
                target_sdk,
                real_sdk
            );
            self.sdk_int = Some(NumberSetting::Value(real_sdk));
        }
        let parsed = self
            .fingerprint
            .as_deref()
            .and_then(FingerprintParts::parse);

        if let Some(parts) = &parsed {
            fill_profile_default(&mut self.brand, parts.brand.clone());
            fill_profile_default(&mut self.product, parts.product.clone());
            fill_profile_default(&mut self.device, parts.device.clone());
            fill_profile_default(&mut self.android_version, parts.release.clone());
            fill_profile_default(&mut self.build_id, parts.build_id.clone());
            // 指纹 incremental 同步进专用字段，保证 Build.VERSION.INCREMENTAL 与
            // ro.build.version.incremental 一致（原先只进 custom_props 会漏掉伪装）
            fill_profile_default(&mut self.incremental, parts.incremental.clone());
        }

        // Build.PRODUCT 的属性来源是 ro.product.name，而本项目的 product 与
        // name 语义相同（产品代号）。两者必须同步，否则 JNI 字段与系统属性
        // 会分别显示新旧值。
        if !has_profile_value(&self.product)
            && let Some(name) = self.name.as_ref().filter(|value| !value.is_empty())
        {
            self.product = Some(name.clone());
        }
        if !has_profile_value(&self.name)
            && let Some(product) = self.product.as_ref().filter(|value| !value.is_empty())
        {
            self.name = Some(product.clone());
        }
        if !has_profile_value(&self.device)
            && let Some(product) = self.product.as_ref().filter(|value| !value.is_empty())
        {
            self.device = Some(product.clone());
        }

        if let Some(parts) = parsed {
            let flavor = format!("{}-{}", parts.product, parts.build_type);
            let description = format!(
                "{}-{} {} {} {} {}",
                parts.product,
                parts.build_type,
                parts.release,
                parts.build_id,
                parts.incremental,
                parts.tags
            );
            let props = self.custom_props.get_or_insert_with(HashMap::new);
            // 指纹派生键：用户没显式写时才注入，并登记为「派生」（不受 patch-only
            // 门控豁免，理由见 MergedAppConfig::derived_props）。
            for (key, value) in [
                ("ro.build.type", parts.build_type),
                ("ro.build.tags", parts.tags),
                ("ro.build.flavor", flavor),
                ("ro.build.description", description),
                ("ro.build.user", "android-build".to_string()),
                ("ro.build.host", "abfarm-release".to_string()),
            ] {
                if !props.contains_key(key) {
                    props.insert(key.to_string(), value);
                    self.derived_props.insert(key.to_string());
                }
            }
        }
    }
}

/// Hard SDK-Cap Anti-Softloop Guard: read the real framework SDK from `/system/build.prop`
/// (cached once per process) and prevent spoofing `sdk_int` higher than the host framework.
fn real_framework_sdk() -> Option<u32> {
    static REAL_SDK: OnceLock<Option<u32>> = OnceLock::new();
    *REAL_SDK.get_or_init(|| {
        let text = std::fs::read_to_string("/system/build.prop").ok()?;
        for line in text.lines() {
            if let Some(val) = line.trim().strip_prefix("ro.build.version.sdk=")
                && let Ok(parsed) = val.trim().parse::<u32>()
            {
                return Some(parsed);
            }
        }
        None
    })
}

impl MergedAppConfig {
    /// Effective Java/Android locale tag (`locale` field or `persist.sys.locale` / `ro.product.locale`).
    pub fn effective_locale(&self) -> Option<&str> {
        if let Some(loc) = field_str(&self.locale) {
            return Some(loc);
        }
        let props = self.custom_props.as_ref()?;
        for key in ["persist.sys.locale", "ro.product.locale"] {
            if let Some(val) = props.get(key) {
                let t = val.trim();
                if !t.is_empty()
                    && t != super::fields::EMPTY_MARKER
                    && t != super::fields::DELETE_MARKER
                {
                    return Some(t);
                }
            }
        }
        None
    }

    /// Effective Java/Android timezone ID (`timezone` field or `persist.sys.timezone`).
    pub fn effective_timezone(&self) -> Option<&str> {
        if let Some(tz) = field_str(&self.timezone) {
            return Some(tz);
        }
        let props = self.custom_props.as_ref()?;
        if let Some(val) = props.get("persist.sys.timezone") {
            let t = val.trim();
            if !t.is_empty()
                && t != super::fields::EMPTY_MARKER
                && t != super::fields::DELETE_MARKER
            {
                return Some(t);
            }
        }
        None
    }

    /// Resolved carrier metadata (`operator_name`, `plmn`, `iso_country`) from `custom_props`.
    pub fn effective_carrier_info(&self) -> (Option<&str>, Option<&str>, Option<&str>) {
        let Some(props) = self.custom_props.as_ref() else {
            return (None, None, None);
        };
        let pick = |keys: &[&str]| -> Option<&str> {
            for k in keys {
                if let Some(v) = props.get(*k) {
                    let t = v.trim();
                    if !t.is_empty()
                        && t != super::fields::EMPTY_MARKER
                        && t != super::fields::DELETE_MARKER
                    {
                        return Some(t);
                    }
                }
            }
            None
        };
        let alpha = pick(&["gsm.sim.operator.alpha", "gsm.operator.alpha"]);
        let plmn = pick(&["gsm.sim.operator.numeric", "gsm.operator.numeric"]);
        let iso = pick(&["gsm.sim.operator.iso-country", "gsm.operator.iso-country"]);
        (alpha, plmn, iso)
    }

    /// Effective live Android ID (16-char lowercase hex) for `Settings.Secure.android_id` Binder hook.
    pub fn effective_android_id(&self) -> Option<String> {
        let raw = field_str(&self.android_id)?.trim();
        if raw.len() == 16 && raw.bytes().all(|b| b.is_ascii_hexdigit()) {
            Some(raw.to_ascii_lowercase())
        } else {
            None
        }
    }

    /// Effective device name reported to `Settings.Global.device_name` / `bluetooth_name`.
    pub fn effective_device_name(&self) -> Option<&str> {
        field_str(&self.marketname).or_else(|| field_str(&self.model))
    }

    /// Reads a normalized string value from `custom_props` (honoring `__EMPTY__` and skipping `__DELETE__`).
    pub fn custom_prop_str(&self, key: &str) -> Option<&str> {
        let val = self.custom_props.as_ref()?.get(key)?;
        if val == super::fields::DELETE_MARKER || val.is_empty() {
            None
        } else if val == super::fields::EMPTY_MARKER {
            Some("")
        } else {
            Some(val.as_str())
        }
    }
}

/// Resolved GPU & Vulkan graphics parameters for GLES/Vulkan/WebGL hooks.
#[derive(Debug, Clone)]
pub struct GpuDetails {
    pub vendor: String,
    pub renderer: String,
    pub gl_version: String,
    pub vulkan_vendor_id: u32,
    pub vulkan_device_id: u32,
}

fn fnv1a_64(seed_str: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in seed_str.as_bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn next_prng(state: &mut u64) -> u64 {
    let mut x = *state ^ (*state << 13);
    x ^= x >> 7;
    x ^= x << 17;
    *state = if x == 0 { 0x9e37_79b9_7f4a_7c15 } else { x };
    *state
}

/// Resolves `${RANDOM_SERIAL}`, `${RANDOM_HEX[:N]}`, `${RANDOM_UUID}`, `${RANDOM_MAC}`,
/// and `${RANDOM_IMEI}` placeholders deterministically from a profile seed.
pub fn resolve_generator_tokens(input: &str, seed_key: &str) -> String {
    if !input.contains("${RANDOM_") {
        return input.to_string();
    }
    let mut st = fnv1a_64(seed_key) ^ fnv1a_64(input);
    let mut out = input.to_string();
    let gen_hex = |s: &mut u64, len: usize| -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut res = String::with_capacity(len);
        for _ in 0..len {
            let v = (next_prng(s) >> 16) as usize % 16;
            res.push(HEX[v] as char);
        }
        res
    };
    while let Some(pos) = out.find("${RANDOM_SERIAL}") {
        const ALNUM: &[u8; 36] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
        let mut serial = String::with_capacity(12);
        for _ in 0..12 {
            let v = (next_prng(&mut st) >> 16) as usize % 36;
            serial.push(ALNUM[v] as char);
        }
        out.replace_range(pos..pos + "${RANDOM_SERIAL}".len(), &serial);
    }
    while let Some(pos) = out.find("${RANDOM_MAC}") {
        let h = gen_hex(&mut st, 12);
        let b = h.as_bytes();
        let mac = format!(
            "{}2:{}{}:{}{}:{}{}:{}{}:{}{}",
            b[0] as char,
            b[2] as char,
            b[3] as char,
            b[4] as char,
            b[5] as char,
            b[6] as char,
            b[7] as char,
            b[8] as char,
            b[9] as char,
            b[10] as char,
            b[11] as char
        );
        out.replace_range(pos..pos + "${RANDOM_MAC}".len(), &mac);
    }
    while let Some(pos) = out.find("${RANDOM_UUID}") {
        let h = gen_hex(&mut st, 32);
        let uuid = format!(
            "{}-{}-4{}-a{}-{}",
            &h[0..8],
            &h[8..12],
            &h[13..16],
            &h[17..20],
            &h[20..32]
        );
        out.replace_range(pos..pos + "${RANDOM_UUID}".len(), &uuid);
    }
    while let Some(pos) = out.find("${RANDOM_IMEI}") {
        const TACS: [&str; 6] = [
            "86194205", "86743206", "35418912", "35897211", "86391405", "35621810",
        ];
        let tac = TACS[(next_prng(&mut st) as usize) % TACS.len()];
        let mut digits = Vec::with_capacity(15);
        for b in tac.bytes() {
            digits.push(b - b'0');
        }
        for _ in 0..6 {
            digits.push(((next_prng(&mut st) >> 8) % 10) as u8);
        }
        let mut sum = 0u32;
        for (idx, &d) in digits.iter().enumerate() {
            let mut v = u32::from(d);
            if idx % 2 == 1 {
                v *= 2;
                if v > 9 {
                    v -= 9;
                }
            }
            sum += v;
        }
        let check = ((10 - (sum % 10)) % 10) as u8;
        digits.push(check);
        let imei: String = digits.into_iter().map(|d| (b'0' + d) as char).collect();
        out.replace_range(pos..pos + "${RANDOM_IMEI}".len(), &imei);
    }
    let mut search_from = 0usize;
    while let Some(rel_pos) = out[search_from..].find("${RANDOM_HEX") {
        let pos = search_from + rel_pos;
        let token_start = pos + "${RANDOM_HEX".len();
        let rest = &out[token_start..];
        let Some(end_rel) = rest.find('}') else {
            break;
        };
        let spec = &rest[..end_rel];
        let count = if let Some(num_s) = spec.strip_prefix(':') {
            num_s.trim().parse::<usize>().unwrap_or(16).clamp(4, 128)
        } else if spec.is_empty() {
            16
        } else {
            // Skip malformed placeholder so subsequent valid tokens still expand.
            search_from = token_start + end_rel + 1;
            continue;
        };
        let hex = gen_hex(&mut st, count);
        out.replace_range(pos..token_start + end_rel + 1, &hex);
        search_from = pos + hex.len();
    }
    out
}

fn parse_hex_u32(raw: Option<&str>) -> Option<u32> {
    let s = raw?.trim();
    if s.is_empty() {
        return None;
    }
    let clean = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);
    u32::from_str_radix(clean, 16).ok()
}

impl MergedAppConfig {
    pub fn resolve_tokens_for(&mut self, package_seed: Option<&str>) {
        let pkg = package_seed.unwrap_or("default");
        let seed = format!(
            "{pkg}|{}|{}|{}|{}",
            self.brand.as_deref().unwrap_or(""),
            self.model.as_deref().unwrap_or(""),
            self.device.as_deref().unwrap_or(""),
            self.fingerprint.as_deref().unwrap_or("")
        );
        if let Some(ref mut v) = self.serial {
            *v = resolve_generator_tokens(v, &format!("{seed}|serial"));
        }
        if let Some(ref mut v) = self.android_id {
            *v = resolve_generator_tokens(v, &format!("{seed}|android_id"));
        }
        if let Some(ref mut v) = self.boot_id {
            *v = resolve_generator_tokens(v, &format!("{seed}|boot_id"));
        } else if self.browser_spoof {
            self.boot_id = Some(resolve_generator_tokens(
                "${RANDOM_UUID}",
                &format!("{seed}|auto_boot_id"),
            ));
        }
        if let Some(ref mut v) = self.wifi_mac {
            *v = resolve_generator_tokens(v, &format!("{seed}|wifi_mac"));
        }
        if let Some(ref mut props) = self.custom_props {
            for (k, v) in props.iter_mut() {
                if v.contains("${RANDOM_") {
                    *v = resolve_generator_tokens(v, &format!("{seed}|prop|{k}"));
                }
            }
        }
    }

    pub fn effective_gpu_details(&self) -> GpuDetails {
        let explicit_vendor = field_str(&self.gpu_vendor).map(str::to_string);
        let explicit_renderer = field_str(&self.gpu_renderer).map(str::to_string);
        let explicit_gl_ver = field_str(&self.gl_version).map(str::to_string);
        let explicit_vk_vendor = parse_hex_u32(field_str(&self.vulkan_vendor_id));
        let explicit_vk_device = parse_hex_u32(field_str(&self.vulkan_device_id));

        let soc = field_str(&self.soc_model)
            .unwrap_or("")
            .to_ascii_lowercase();
        let plat = field_str(&self.soc_platform)
            .unwrap_or("")
            .to_ascii_lowercase();
        let hw = field_str(&self.hardware).unwrap_or("").to_ascii_lowercase();
        let brand = field_str(&self.brand).unwrap_or("").to_ascii_lowercase();

        let (def_v, def_r, def_gl, def_vkv, def_vkd) = if soc.contains("8850") || plat == "canoe" {
            (
                "Qualcomm",
                "Adreno (TM) 840",
                "OpenGL ES 3.2 V@0840.0",
                0x5143u32,
                0x4400_8400u32,
            )
        } else if soc.contains("8750") || plat == "sun" {
            (
                "Qualcomm",
                "Adreno (TM) 830",
                "OpenGL ES 3.2 V@0800.0",
                0x5143,
                0x4305_1000,
            )
        } else if soc.contains("8650") || plat == "pineapple" {
            (
                "Qualcomm",
                "Adreno (TM) 750",
                "OpenGL ES 3.2 V@0762.0",
                0x5143,
                0x4305_0a01,
            )
        } else if soc.contains("8550") || plat == "kalama" {
            (
                "Qualcomm",
                "Adreno (TM) 740",
                "OpenGL ES 3.2 V@0702.0",
                0x5143,
                0x4305_0a00,
            )
        } else if soc.contains("8450") || soc.contains("8475") || plat == "taro" {
            (
                "Qualcomm",
                "Adreno (TM) 730",
                "OpenGL ES 3.2 V@0676.0",
                0x5143,
                0x0730_0000,
            )
        } else if soc.contains("765") || soc.contains("7+ gen") {
            (
                "Qualcomm",
                "Adreno (TM) 732",
                "OpenGL ES 3.2 V@0700.0",
                0x5143,
                0x0732_0000,
            )
        } else if soc.contains("tensor g6") || plat == "laguna" || hw.contains("kodiak") {
            (
                "Imagination Technologies",
                "PowerVR DXT-48-1536",
                "OpenGL ES 3.2 build 25.1@6812304",
                0x1010,
                0x3610_1001,
            )
        } else if soc.contains("tensor g4") || plat == "zumapro" {
            (
                "ARM",
                "Mali-G715",
                "OpenGL ES 3.2 v1.r49p0",
                0x13B5,
                0xb8a2_0000,
            )
        } else if soc.contains("tensor g3") || plat == "zuma" {
            (
                "ARM",
                "Mali-G715",
                "OpenGL ES 3.2 v1.r47p0",
                0x13B5,
                0xb8a0_0000,
            )
        } else if soc.contains("tensor") || hw.contains("oriole") || hw.contains("cheetah") {
            (
                "ARM",
                "Mali-G710",
                "OpenGL ES 3.2 v1.r44p0",
                0x13B5,
                0xa860_0000,
            )
        } else if soc.contains("6991") || plat.contains("mt6991") {
            (
                "ARM",
                "Immortalis-G925 MC12",
                "OpenGL ES 3.2 v1.r51p0",
                0x13B5,
                0xc86b_0000,
            )
        } else if soc.contains("6989")
            || plat.contains("mt6989")
            || soc.contains("dimensity")
            || hw.starts_with("mt")
        {
            (
                "ARM",
                "Mali-G720-Immortalis MC12",
                "OpenGL ES 3.2 v1.r48p0",
                0x13B5,
                0xc86a_0000,
            )
        } else if soc.contains("2400") || plat.contains("s5e9945") {
            (
                "Samsung",
                "Samsung Xclipse 940",
                "OpenGL ES 3.2",
                0x144D,
                0x9400_0000,
            )
        } else if soc.contains("exynos") || plat.contains("exynos") || plat.contains("s5e") {
            (
                "ARM",
                "Mali-G78",
                "OpenGL ES 3.2 v1.r38p1",
                0x13B5,
                0x9202_0010,
            )
        } else if brand == "google" {
            (
                "ARM",
                "Mali-G715",
                "OpenGL ES 3.2 v1.r49p0",
                0x13B5,
                0xb8a2_0000,
            )
        } else {
            (
                "Qualcomm",
                "Adreno (TM) 750",
                "OpenGL ES 3.2 V@0762.0",
                0x5143,
                0x4305_0a01,
            )
        };

        GpuDetails {
            vendor: explicit_vendor.unwrap_or_else(|| def_v.to_string()),
            renderer: explicit_renderer.unwrap_or_else(|| def_r.to_string()),
            gl_version: explicit_gl_ver.unwrap_or_else(|| def_gl.to_string()),
            vulkan_vendor_id: explicit_vk_vendor.unwrap_or(def_vkv),
            vulkan_device_id: explicit_vk_device.unwrap_or(def_vkd),
        }
    }

    /// Effective boot UUID for `/proc/sys/kernel/random/boot_id` when configured or browser shield active.
    pub fn effective_boot_id(&self) -> Option<String> {
        if let Some(raw) = field_str(&self.boot_id) {
            return Some(raw.trim().to_string());
        }
        if self.browser_spoof {
            let seed = format!(
                "{}|{}|{}|{}",
                self.brand.as_deref().unwrap_or(""),
                self.model.as_deref().unwrap_or(""),
                self.device.as_deref().unwrap_or(""),
                self.fingerprint.as_deref().unwrap_or("")
            );
            return Some(resolve_generator_tokens(
                "${RANDOM_UUID}",
                &format!("{seed}|auto_boot_id"),
            ));
        }
        None
    }

    /// Effective normalized Wi-Fi MAC (`aa:bb:cc:dd:ee:ff`) if configured.
    pub fn effective_wifi_mac(&self) -> Option<String> {
        let raw = field_str(&self.wifi_mac)?.trim();
        if raw.len() == 17 && raw.bytes().filter(|&b| b == b':').count() == 5 {
            Some(raw.to_ascii_lowercase())
        } else {
            None
        }
    }

    /// Effective `(lat, lon)` pair when GPS location spoofing is configured.
    pub fn effective_location(&self) -> Option<(f64, f64)> {
        match (self.location_lat, self.location_lon) {
            (Some(lat), Some(lon))
                if lat.is_finite()
                    && lon.is_finite()
                    && (-90.0..=90.0).contains(&lat)
                    && (-180.0..=180.0).contains(&lon) =>
            {
                Some((lat, lon))
            }
            _ => None,
        }
    }

    /// Returns true if any feature requiring the pure-Zygisk BinderProxy engine is enabled.
    pub fn needs_binder_hook(&self) -> bool {
        let (alpha, plmn, iso) = self.effective_carrier_info();
        let has_carrier = alpha.is_some() || plmn.is_some() || iso.is_some();
        let has_installer = field_str(&self.spoof_installer).is_some();
        let has_android_id = self.effective_android_id().is_some();
        let has_ram = self.ram_gb.is_some_and(|r| r > 0);
        let has_loc = self.effective_location().is_some();
        let has_locale = self.effective_locale().is_some();
        let has_mac = self.effective_wifi_mac().is_some();
        let has_device_name = self.effective_device_name().is_some();
        self.hide_vpn
            || self.hide_adb
            || self.browser_spoof
            || has_device_name
            || has_installer
            || has_carrier
            || has_android_id
            || has_ram
            || has_loc
            || has_locale
            || has_mac
    }

    /// Returns true if native PLT/GL/uname/ifaddrs/proc/sys/statfs/sysinfo hooks should be installed.
    pub fn needs_native_hook(&self) -> bool {
        let has_soc =
            field_str(&self.soc_model).is_some() || field_str(&self.soc_platform).is_some();
        self.hide_vpn
            || self.browser_spoof
            || has_soc
            || field_str(&self.gpu_vendor).is_some()
            || field_str(&self.gpu_renderer).is_some()
            || field_str(&self.gl_version).is_some()
            || field_str(&self.vulkan_vendor_id).is_some()
            || field_str(&self.vulkan_device_id).is_some()
            || self.ram_gb.is_some_and(|r| r > 0)
            || self.storage_gb.is_some_and(|s| s > 0)
            || self.battery_mah.is_some_and(|b| b > 0)
            || self.uptime_secs.is_some_and(|u| u > 0)
            || self.effective_boot_id().is_some()
            || self.effective_wifi_mac().is_some()
    }
}
