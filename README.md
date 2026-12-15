# HollowX

**HollowX** is a zero-LSPosed Zygisk Android device identity & environment spoofer with a **Material 3 Expressive** animated WebUI — built on top of [Seyud/device_faker](https://github.com/Seyud/device_faker) (GPL-3.0-or-later).

## Key Features

- **Zero-LSPosed Zygisk COW Engine (from `device_faker`):** Per-process Copy-on-Write Bionic property area spoofing + JNI `android.os.Build` patching with zero system-wide side effects.
- **Per-App Android ID (SSAID) Manager (Zero-LSPosed):** Pre-zygote `settings_ssaid.xml` editing with automatic ABX binary XML & plain XML detection, unique 16-hex IDs per package, and automatic backup/restore on disable or uninstall.
- **Boot-Guard Auto-Recovery & Prop Safety Auditor:** Detects 2 consecutive incomplete boots and enters Safe Mode automatically; real-time WebUI auditor flags risky or mismatched properties.
- **Offline Device Vault (16 Curated Flagships + 54,827 Guise Catalog Devices):** 100% offline searchable device catalog with brand filter and 1-tap randomizer.
- **Per-App Carrier, SIM, Timezone & Locale Spoofer:** Integrated 1,670 global mobile carriers + 8 quick region presets applied via Zygisk COW custom properties — no LSPosed and no reboot required.
- **Material 3 Expressive WebUI:** Dynamic M3 color seeds (Cobalt, Teal, Indigo, Amber, Rose), tonal surfaces, smooth spring motion, and 5-tab swipeable navigation.

## License & Upstream Attributions

HollowX is free software released under **GPL-3.0-or-later**. See [LICENSE](LICENSE) and [NOTICES](NOTICES).

- **Device Faker** — Copyright (c) 2025-2026 [Seyud](https://github.com/Seyud/device_faker) (GPL-3.0-or-later): Core Rust Zygisk COW property engine, companion service, and Vue 3 WebUI architecture.
- **Guise** — Author & Maintainer: [Lecheeel](https://github.com/Lecheeel/Guise) (Apache License 2.0): Offline 54,827 Google Play certified device catalog, 1,670 global carrier/PLMN catalog (upstream `mcc-mnc-list.json` MIT Copyright (c) 2016 Peter Bakondy), and telephony carrier property mapping.
- **DeviceSpoofLab-Magisk** — [yubunus](https://github.com/yubunus/DeviceSpoofLab-Magisk) (MIT License): Pre-zygote ABX/XML `settings_ssaid.xml` editing approach, Boot-Guard stability watcher, prop safety rules, and curated Pixel/Galaxy build fingerprints.
