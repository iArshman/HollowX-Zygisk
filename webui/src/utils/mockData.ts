// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2025-2026 Seyud
// Device Faker: https://github.com/Seyud/device_faker

// Development preview mock data (excluded from production builds)
export const mockConfig = `
# HollowX Device Profile Configuration
stealth_boot_state = true
stealth_selinux = true
stealth_anti_emulator = true

[global]
enabled = true
template = "pixel_9_pro_xl"
hide_vpn = true
browser_spoof = true
drm_security_level = "L1"

[templates.pixel_9_pro_xl]
manufacturer = "Google"
brand = "google"
model = "Pixel 9 Pro XL"
device = "komodo"
product = "komodo"
name = "komodo"
android_version = "15"
sdk_int = 35
build_id = "AP4A.250205.002"
security_patch = "2026-02-05"
soc_model = "Tensor G4"
soc_platform = "zumapro"
drm_security_level = "L1"
hide_vpn = true
browser_spoof = true
fingerprint = "google/komodo/komodo:15/AP4A.250205.002/12821495:user/release-keys"

[templates.galaxy_s24_ultra]
packages = [
    "com.netflix.mediaclient",
]
manufacturer = "samsung"
brand = "samsung"
model = "SM-S928B"
device = "e3q"
product = "e3qxxx"
name = "e3qxxx"
android_version = "14"
sdk_int = 34
soc_model = "Snapdragon 8 Gen 3"
drm_security_level = "L1"
hide_vpn = true
fingerprint = "samsung/e3qxxx/e3q:14/UP1A.231005.007/S928BXXS4AXK4:user/release-keys"

[templates.rog_phone_8_pro]
packages = [
    "com.tencent.ig",
    "com.supercell.brawlstars",
]
manufacturer = "asus"
brand = "asus"
model = "ASUS_AI2401"
device = "AI2401"
product = "WW_AI2401"
name = "WW_AI2401"
android_version = "14"
sdk_int = 34
soc_model = "Snapdragon 8 Gen 3"
fingerprint = "asus/WW_AI2401/AI2401:14/UKQ1.231003.002/34.1420.1420.418:user/release-keys"

[[apps]]
package = "com.android.chrome"
manufacturer = "Google"
brand = "google"
model = "Pixel 9 Pro XL"
device = "komodo"
product = "komodo"
name = "komodo"
browser_spoof = true
hide_vpn = true
android_id = "a4f9c2810b7e34d1"
fingerprint = "google/komodo/komodo:15/AP4A.250205.002/12821495:user/release-keys"

[[apps]]
package = "com.instagram.android"
manufacturer = "Google"
brand = "google"
model = "Pixel 9 Pro XL"
device = "komodo"
product = "komodo"
name = "komodo"
hide_vpn = true
hide_adb = true
android_id = "c71e84d29a0f53b6"
fingerprint = "google/komodo/komodo:15/AP4A.250205.002/12821495:user/release-keys"
`

export const mockModuleProp = `
id=hollowx
name=HollowX
version=v2.0.3
versionCode=20261217
author=Arshman
description=Device Identity & Privacy Engine
`

export const mockInstalledApps = [
  {
    packageName: 'com.netflix.mediaclient',
    appName: 'Netflix',
    versionName: '8.141.1',
    versionCode: 51124,
    installed: true,
    isSystem: false,
  },
  {
    packageName: 'com.android.chrome',
    appName: 'Chrome',
    versionName: '132.0.6834.163',
    versionCode: 683416333,
    installed: true,
    isSystem: false,
  },
  {
    packageName: 'com.tencent.ig',
    appName: 'PUBG Mobile',
    versionName: '3.6.0',
    versionCode: 19625,
    installed: true,
    isSystem: false,
  },
  {
    packageName: 'com.instagram.android',
    appName: 'Instagram',
    versionName: '364.0.0.35',
    versionCode: 691234567,
    installed: true,
    isSystem: false,
  },
  {
    packageName: 'com.supercell.brawlstars',
    appName: 'Brawl Stars',
    versionName: '59.197',
    versionCode: 59197,
    installed: true,
    isSystem: false,
  },
  {
    packageName: 'com.whatsapp',
    appName: 'WhatsApp',
    versionName: '2.25.2.84',
    versionCode: 250284,
    installed: true,
    isSystem: false,
  },
  {
    packageName: 'com.spotify.music',
    appName: 'Spotify',
    versionName: '9.0.14',
    versionCode: 121942108,
    installed: true,
    isSystem: false,
  },
  {
    packageName: 'com.android.settings',
    appName: 'Settings',
    versionName: '15',
    versionCode: 35,
    installed: true,
    isSystem: true,
  },
]
