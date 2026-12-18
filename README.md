<div align="center">

<img src="assets/banner.jpg" alt="HollowX — Android Device Spoofer" width="100%" />

<h1>HollowX</h1>

<p>
  <strong>Per-app &amp; global Android device spoofing, Android ID (SSAID), Widevine DRM, carrier/location, and anti-leak flags — without LSPosed.</strong>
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
  <a href="#product-preview"><strong>Screenshots</strong></a>
  &nbsp;•&nbsp;
  <a href="#features"><strong>Features</strong></a>
  &nbsp;•&nbsp;
  <a href="#quick-start"><strong>Quick Start</strong></a>
</p>

</div>

---

## Overview

**HollowX** is a lightweight, zero-LSPosed Zygisk module with a clean **Material 3 Expressive WebUI**. Spoof your device globally or per app with separate controls for each package, including Work Profile and Clone/Dual App instances, while keeping hardware, chipset, GPU, and custom-property overrides tucked inside collapsible **Advanced** panels.

> **Note:** HollowX focuses on device identity spoofing and anti-leak overrides—it is **not** a Play Integrity Fix module.

---

## Features

- **Global Spoof + Per-App Spoof**  
  Run **Global Spoof** across non-system apps while automatically protecting core Android services, **and** override individual packages with different device profiles—or leave Global Spoof off and spoof only selected apps. Enabling Global or Per-App spoofing prompts you to pick a target device first.
- **Work Profile &amp; Clone / Dual App Support**  
  Automatically detects multi-user installs (`Work • u10`, `Clone • u999`, secondary users) with dedicated **Work** and **Clone** filter chips and per-user override switches so cloned or work-profile apps are clearly distinguished from personal installs.
- **Per-App Android ID (SSAID)**  
  Assign any package its own 16-hex **Android ID (SSAID)** with a 1-tap randomizer—applies immediately on app relaunch and persists across reboots via ABX/XML patching.
- **Spoof &amp; Anti-Leak Flags**  
  Toggle **Hide VPN**, **Hide Developer Mode**, **Browser Fingerprint Spoof**, **Spoof Play Store Installer** (`com.android.vending`), and **Widevine DRM Level** (`L1` / `L3`) globally or per app.
- **54,827+ Certified Devices, 1,670 Carriers &amp; Quick Location**  
  Search over **54,800 Google Play certified devices**, pick from **16 flagship presets**, apply **1,670 offline carrier/PLMN/timezone profiles**, or set quick GPS coordinates—plus export/import reusable `.persona` profiles.
- **Live System Properties Inspector**  
  Verify **Model**, **Brand**, **Device**, **Build ID**, **Security Patch**, **System Fingerprint**, **Widevine DRM**, **Hardware Specs**, **GPU**, **Wi-Fi MAC**, and more directly on the Home screen with a **Spoofed / Real** toggle and tap-to-copy.
- **System Stealth &amp; Boot-Guard**  
  Configure bootloader, Verified Boot, ADB, and emulator/custom-ROM stealth flags in Settings. Built-in **Boot-Guard** tracks incomplete startups after `post-fs-data` and enters `safe_mode` after 2 consecutive failed boots (reverting SSAID edits, skipping stealth props, and pausing Zygisk/companion spoofing; pre-`post-fs-data` kernel/bootloader panics are outside its scope).
- **Clean Dark-First WebUI**  
  Dark-first Material 3 Expressive interface with **Glass** (frosted translucent) and **Solid** surface styles, 4 curated color palettes (**Teal**, **Green**, **Mono**, **Blue**), `Roboto Flex` typography, and an offline 13 KB bundled icon subset.
- **Instant Apply — No Reboot Required**  
  Switch profiles, toggle flags, or update per-app configs and tap **Relaunch**—changes take effect immediately (SSAID-only persistence applies on next boot).

---

## Product Preview

<table>
  <tr>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-dashboard.png" alt="HollowX Home Dashboard" width="240" /><br />
      <strong>Home Dashboard</strong><br />
      <sub>Global Spoof, Per-App &amp; SSAID stats, Boot-Guard</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-inspector.png" alt="System Properties Inspector" width="240" /><br />
      <strong>System Properties</strong><br />
      <sub>Live Spoofed vs Real inspector &amp; tap-to-copy</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-apps.png" alt="Per-App Spoof with Work and Clone Filters" width="240" /><br />
      <strong>Per-App Spoof</strong><br />
      <sub>Work &amp; Clone filter chips, per-user badges &amp; toggles</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-app-config.png" alt="Per-App Spoof Configuration" width="240" /><br />
      <strong>Per-App Config</strong><br />
      <sub>Device profile, Android ID (SSAID) &amp; anti-leak flags</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-profiles.png" alt="Saved Device Profiles" width="240" /><br />
      <strong>Saved Profiles</strong><br />
      <sub>Reusable device profiles &amp; 1-tap assignment</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-settings.png" alt="Appearance, System Stealth and Boot-Guard" width="240" /><br />
      <strong>Settings &amp; Stealth</strong><br />
      <sub>Glass/Solid surfaces, palettes, stealth &amp; Boot-Guard</sub>
    </td>
  </tr>
</table>

---

## Quick Start

1. **Download** the CI-built flashable ZIP (`HollowX-v*.zip`) from [**GitHub Releases**](https://github.com/iArshman/HollowX-Zygisk/releases/latest) (do **not** flash GitHub's raw source archive — compiled `arm64-v8a.so` / `armeabi-v7a.so` binaries are built by CI or `cargo run -p xtask -- build -r`).
2. **Flash** the ZIP in **KernelSU**, **KernelSU-Next**, **APatch**, or **Magisk** (with **ZygiskNext**, **ReZygisk**, or built-in Magisk Zygisk enabled) and reboot once.
3. **Open WebUI**: Built-in on **KernelSU**, **KernelSU-Next**, and **APatch**. **Magisk has no built-in WebUI** — install **KsuWebUIStandalone** or **MMRL / WebUI-X** (then launch from that app, Magisk's Action button, or `hollowx open-webui`).
4. **Select a Device** for Global Spoof or individual apps, then tap **Relaunch**—changes take effect immediately.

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
