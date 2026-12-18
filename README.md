<div align="center">

<img src="assets/banner.jpg" alt="HollowX — Device Identity & Privacy Engine" width="100%" />

<h1>HollowX</h1>

<p>
  <strong>Complete Android device identity, privacy shields, Widevine DRM, carrier, and per-app Android ID control — without LSPosed.</strong>
</p>

<p>
  <a href="https://github.com/iArshman/HollowX-Zygisk/releases/latest">
    <img src="https://img.shields.io/github/v/release/iArshman/HollowX-Zygisk?style=for-the-badge&label=Download&color=2dd4bf" alt="Latest Release" />
  </a>
  <img src="https://img.shields.io/badge/Android-10%20--%2016-38bdf8?style=for-the-badge&logo=android&logoColor=white" alt="Android 10 to 16" />
  <img src="https://img.shields.io/badge/Root-KernelSU%20%7C%20APatch%20%7C%20Magisk-4ade80?style=for-the-badge" alt="Root Support" />
  <img src="https://img.shields.io/badge/License-GPL--3.0-64748b?style=for-the-badge" alt="GPL-3.0 License" />
</p>

<p>
  <a href="https://github.com/iArshman/HollowX-Zygisk/releases/latest"><strong>Download Latest Flashable ZIP</strong></a>
  &nbsp;•&nbsp;
  <a href="#product-preview"><strong>UI Showcase</strong></a>
  &nbsp;•&nbsp;
  <a href="#features"><strong>Features</strong></a>
  &nbsp;•&nbsp;
  <a href="#quick-start"><strong>Quick Start</strong></a>
</p>

</div>

---

## Why HollowX?

**HollowX** is a lightweight, zero-LSPosed Zygisk module paired with a clean **Material 3 Expressive WebUI**. Every everyday privacy and identity toggle is presented in plain English—while full hardware, chipset, GPU, and custom-property controls stay cleanly tucked inside **Advanced** sections for power users.

Whether you want your entire phone to appear as a flagship Pixel, disguise a gaming app as a ROG Phone, protect browsers from fingerprinting, hide VPN or Developer Mode, control Widevine HD/SD streaming, or give specific apps a fresh Private App ID—HollowX handles it all from one place with zero extra frameworks.

> **Note:** HollowX is focused on device identity spoofing and anti-leak privacy—it is **not** a Play Integrity Fix module.

---

## Features

- **Global + Per-App Simultaneous Mode**  
  Run a **Main Profile** across your device while automatically protecting core Android services, **and** override individual apps with completely different phones at the same time—or keep your real phone untouched and customize only specific apps.
- **One-Tap Privacy Shields**  
  Toggle **Hide VPN**, **Hide Developer Mode**, **Browser & Web Privacy** (WebView & browser anti-fingerprinting), **Pretend Installed from Play Store**, and **Streaming Quality (Widevine HD L1 / Standard L3)** globally or per app.
- **Unified Private App ID (Android ID)**  
  Give any app its own unique 16-character Android ID with one switch and a 1-tap **New ID** generator—applies immediately on app relaunch and persists across reboots.
- **54,827+ Certified Phones, 1,670 Carriers & Quick Location**  
  Search over **54,800 Google Play certified devices**, pick from **16 flagship presets**, apply **1,670 global carrier/SIM/timezone profiles** completely offline, or tap a **Quick Location** city preset—plus share reusable `.persona` profiles.
- **Live "What Apps See" Inspector**  
  Verify **Model**, **Brand**, **Device**, **Build ID**, **Security Patch**, **System Fingerprint**, **Streaming Quality**, **Hardware Specs**, **Graphics**, **Wi-Fi Address**, and more right on the Home screen with an **Active / Real** comparison toggle and 1-tap copy.
- **System Stealth & Auto-Recovery (Boot-Guard)**  
  Enable **Hide Unlocked Bootloader**, **Normal Security Status**, **Hide USB Debugging**, and **Hide Custom ROM & Emulator Traces** in Settings. Built-in **Boot-Guard Auto-Recovery** tracks incomplete Android startups after `post-fs-data` and automatically enters `safe_mode` after 2 consecutive failed boots (reverting SSAID edits, skipping stealth props, and pausing Zygisk/companion spoofing; it does not cover pre-`post-fs-data` kernel/bootloader panics).
- **Material 3 Expressive WebUI & 4-Axis Appearance Studio**  
  Crafted with Material 3 Expressive motion, sculptural organic shape badges, wavy progress bars, 7-shape morphing loaders, and connected corner-morphing buttons. Customize **Dark / Light / Auto**, **7 tonal palettes + custom hex seed** (CIE L\*a\*b\* / LCH), **Standard / Medium / High contrast**, **Square / Rounded / Full shape scales**, **4 typefaces** (`Roboto Flex`, `Roboto`, `Roboto Serif`, `System`) with **Emphasized Headlines**, and **Expressive spring vs Standard motion**—all offline-ready with a 13 KB bundled icon subset.
- **Instant Changes — No Reboot Required**  
  Switch phones, toggle shields, or assign per-app profiles and simply tap **Relaunch**—changes take effect right away (permanent SSAID edits require a reboot).

---

## Product Preview

<table>
  <tr>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-dashboard.png" alt="HollowX Home Dashboard" width="240" /><br />
      <strong>Home Dashboard</strong><br />
      <sub>Active phone identity, shields &amp; quick stats</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-inspector.png" alt="What Apps See Live Inspector" width="240" /><br />
      <strong>What Apps See</strong><br />
      <sub>Live Disguised vs Real view &amp; tap-to-copy</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-apps.png" alt="Per-App Privacy and Identity List" width="240" /><br />
      <strong>Per-App Controls</strong><br />
      <sub>Browser Privacy, Private ID &amp; Streaming badges</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-app-config.png" alt="Per-App Identity and Privacy Shields" width="240" /><br />
      <strong>App Privacy Sheet</strong><br />
      <sub>Unified Private App ID, Privacy Shields &amp; Mode</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-profiles.png" alt="Saved Phone Profiles" width="240" /><br />
      <strong>Saved Profiles</strong><br />
      <sub>Reusable phone profiles &amp; 1-tap app assignment</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-settings.png" alt="Expressive Appearance Studio, System Stealth and Recovery" width="240" /><br />
      <strong>Appearance &amp; Stealth</strong><br />
      <sub>M3E theme studio, stealth toggles &amp; recovery</sub>
    </td>
  </tr>
</table>

---

## Quick Start

1. **Download** the CI-built flashable ZIP (`HollowX-v*.zip`) from [**GitHub Releases**](https://github.com/iArshman/HollowX-Zygisk/releases/latest) (do **not** flash GitHub's raw source archive — compiled `arm64-v8a.so` / `armeabi-v7a.so` binaries are built by CI or `cargo run -p xtask -- build -r`).
2. **Flash** the ZIP in **KernelSU**, **KernelSU-Next**, **APatch**, or **Magisk** (with **ZygiskNext**, **ReZygisk**, or built-in Magisk Zygisk enabled) and reboot once.
3. **Open WebUI**: Built-in on **KernelSU**, **KernelSU-Next**, and **APatch**. **Magisk has no built-in WebUI** — install **KsuWebUIStandalone** or **MMRL / WebUI-X** (then launch from that app, Magisk's Action button, or `hollowx open-webui`).
4. **Pick a Profile** (Main Profile, per-app overrides, or both) and tap **Relaunch** on your target apps—changes apply immediately.

---

## Compatibility

| Requirement | Supported |
| :--- | :--- |
| **Android Version** | Android 10 – 16 |
| **Root Manager** | KernelSU, KernelSU-Next, APatch (built-in WebUI); Magisk (WebUI via KsuWebUIStandalone or MMRL / WebUI-X) |
| **Zygisk Provider** | ZygiskNext, ReZygisk, built-in Magisk Zygisk |
| **LSPosed** | **Not required** |

---

## License

Released under **GPL-3.0-or-later**. See [LICENSE](LICENSE) and [NOTICES](NOTICES).
