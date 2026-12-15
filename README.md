# HollowX

**HollowX** is a zero-LSPosed Zygisk Android device identity & environment spoofer designed for KernelSU, APatch, and Magisk (ZygiskNext / ReZygisk), paired with a native Material 3 WebUI.

## Key Capabilities

- **Zero-LSPosed Zygisk COW Engine** — In-process copy-on-write system property spoofing and JNI `android.os.Build` overrides with automatic library unload (`DlClose`).
- **Global + Per-App Simultaneous Mode** — Apply a Global device & region profile across all apps (with built-in core system package protection and custom exclusions), while overriding any individual app with its own Per-App identity—or run in **Per-App Only** mode.
- **Unified Per-App Controls** — Configure device model, SIM/carrier/region/timezone/locale, per-app 16-hex Android ID (SSAID), and advanced build properties from a single Material 3 sheet per app.
- **54,827 Real Devices + 1,670 Global Carriers Offline** — Built-in searchable Google Play certified device catalog, 16 curated full-fingerprint flagship builds, and 1,670 carrier presets.
- **Safe Per-App SSAID & Boot-Guard Recovery** — ABX-aware `settings_ssaid.xml` patching with first-touch backup and automatic Safe Mode revert after 2 incomplete boots.
- **Material 3 WebUI** — 4-tab Android-native interface (`Home`, `Apps`, `Profiles`, `Settings`) with 5 Material You accent seeds and Light/Dark/System themes.

## Configuration Path

`/data/adb/hollowx/config/config.toml`

## License

Released under **GPL-3.0-or-later**. See [LICENSE](LICENSE) and [NOTICES](NOTICES) for open-source attributions.
