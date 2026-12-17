<div align="center">

<img src="assets/banner.jpg" alt="HollowX — Precision Android Identity & Environment Engine" width="100%" />

<h1>HollowX</h1>

<p>
  <strong>Complete Android device identity, Widevine DRM, carrier, and Android ID control — without LSPosed.</strong>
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

**HollowX** is a lightweight, zero-LSPosed Zygisk module paired with an Android-native **Material 3 Expressive WebUI**. Whether you want your entire phone to appear as a flagship Pixel, need a gaming tablet identity only for specific games, want Widevine L1/L3 control for media apps, or need isolated Android IDs and carrier regions per app — HollowX handles everything cleanly from one place with zero extra frameworks.

---

## Features

- **Global + Per-App Simultaneous Mode**  
  Run a **Main Profile** across your device while automatically protecting core Android services, **and** override specific apps with completely different phones at the same time — or switch to **Per-App Only** mode so the rest of your system stays untouched.
- **Live 12-Field Identity Inspector**  
  Verify **Model**, **Brand**, **Manufacturer**, **Device**, **Name**, **Build Fingerprint**, **Vendor Fingerprint**, **Build ID**, **Security Patch**, **Serial**, **SoC Platform**, and **Hardware** right from the Home tab with live **Spoofed / Original** status indicators, a **`Spoofed` / `Original`** toggle, and 1-tap copy.
- **54,827+ Certified Phones & 1,670 Global Carriers Offline**  
  Search over **54,800 Google Play certified devices**, pick from **16 ready-to-use flagship presets**, or apply **1,670 worldwide carrier, SIM, timezone, and locale profiles** completely offline — plus import/export shareable `.persona` files.
- **Widevine DRM Level Control (`L1` / `L3`)**  
  Override Widevine MediaDrm security level globally or per individual app for streaming and media compatibility.
- **Per-App Android ID (SSAID) Manager**  
  Assign a unique random 16-hex Android ID per app, view active IDs, and revert any or all apps back to hardware defaults in one tap.
- **Stealth & Hardening + Anti-Softloop Safety**  
  Enable **Verified Boot (`green` / `locked`)**, **SELinux Enforcing props**, **ADB/USB debug masking**, and **Anti-Emulator** hardening directly in Settings. Built-in **SDK-Cap Protection** and **Boot-Guard Auto-Recovery** automatically keep your device safe from softloops.
- **Instant Changes — No Reboot Required**  
  Tweak profiles, assign devices, or switch carriers and simply force-stop/relaunch the target app.

---

## Product Preview

<table>
  <tr>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-dashboard.png" alt="HollowX Status Dashboard" width="240" /><br />
      <strong>Home Dashboard</strong><br />
      <sub>Active Main Profile, app counts & live spoof status</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-inspector.png" alt="Live 12-Field Identity Inspector" width="240" /><br />
      <strong>12-Field Live Inspector</strong><br />
      <sub>Live Spoofed vs Original diff &amp; tap-to-copy</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-apps.png" alt="Per-App Spoofing List" width="240" /><br />
      <strong>Per-App Controls</strong><br />
      <sub>Custom device, carrier & DRM badges per app</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-app-config.png" alt="Per-App Configuration Sheet" width="240" /><br />
      <strong>App Spoofing Sheet</strong><br />
      <sub>Phone preset, Widevine DRM, Carrier & Device ID</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-profiles.png" alt="Identity Personas & Templates" width="240" /><br />
      <strong>Personas & Presets</strong><br />
      <sub>Reusable profiles & 1-tap .persona sharing</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/ui-settings.png" alt="Stealth, Hardening & Safety Settings" width="240" /><br />
      <strong>Stealth & Recovery</strong><br />
      <sub>Hardening toggles, Boot-Guard & clean reset</sub>
    </td>
  </tr>
</table>

---

## Quick Start

1. **Download** the latest flashable ZIP (`HollowX-v*.zip`) from [**GitHub Releases**](https://github.com/iArshman/HollowX-Zygisk/releases/latest).
2. **Flash** the ZIP in **KernelSU**, **APatch**, or **Magisk** (with **ZygiskNext** or **ReZygisk** active) and reboot once.
3. **Open WebUI** directly from your root manager's module card.
4. **Pick a Profile** (Global, Per-App, or both) and force-stop/relaunch your target apps — changes take effect immediately.

---

## Compatibility

| Requirement | Supported |
| :--- | :--- |
| **Android Version** | Android 10 – 16 |
| **Root Manager** | KernelSU, KernelSU-Next, APatch, Magisk |
| **Zygisk Provider** | ZygiskNext, ReZygisk, built-in Zygisk |
| **LSPosed** | **Not required** |

---

## License

Released under **GPL-3.0-or-later**. See [LICENSE](LICENSE) and [NOTICES](NOTICES).
