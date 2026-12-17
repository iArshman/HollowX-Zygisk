// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2025-2026 Seyud
// Device Faker: https://github.com/Seyud/device_faker
// Curated flagship device presets & hardware profiles (with DeviceSpoofLabs-CN additions)

import type { Template } from '../types'

export type PresetTier = 'flagship' | 'gaming' | 'midrange'

export interface OfflineDevicePreset {
  id: string
  displayName: string
  brand: string
  manufacturer: string
  model: string
  device: string
  product: string
  hardware?: string
  board?: string
  socModel: string
  socPlatform?: string
  securityPatch?: string
  firstApiLevel?: number
  dpi?: number
  ramGb?: number
  storageGb?: number
  batteryMah?: number
  gpuVendor?: string
  gpuRenderer?: string
  glVersion?: string
  vulkanVendorId?: string
  vulkanDeviceId?: string
  androidVersion: string
  sdkInt: number
  buildId: string
  displayId: string
  incremental: string
  fingerprint: string
  characteristics: string
  tier: PresetTier
  tagline: string
}

export const OFFLINE_DEVICE_PRESETS: OfflineDevicePreset[] = [
  {
    id: 'pixel_11_pro_a17',
    displayName: 'Google Pixel 11 Pro',
    brand: 'google',
    manufacturer: 'Google',
    model: 'Pixel 11 Pro',
    device: 'kodiak',
    product: 'kodiak',
    hardware: 'kodiak',
    board: 'kodiak',
    socModel: 'Tensor G6',
    socPlatform: 'laguna',
    ramGb: 16,
    storageGb: 512,
    batteryMah: 5200,
    gpuVendor: 'Imagination Technologies',
    gpuRenderer: 'PowerVR DXT-48-1536',
    glVersion: 'OpenGL ES 3.2 build 25.1@6812304',
    vulkanVendorId: '0x1010',
    vulkanDeviceId: '0x36101001',
    androidVersion: '17',
    sdkInt: 37,
    firstApiLevel: 37,
    securityPatch: '2026-10-05',
    buildId: 'DP1A.261005.008',
    displayId: 'DP1A.261005.008',
    incremental: '16824110',
    fingerprint: 'google/kodiak/kodiak:17/DP1A.261005.008/16824110:user/release-keys',
    characteristics: 'nosdcard',
    tier: 'flagship',
    tagline: 'Next-gen Tensor G6 flagship · Android 17',
  },
  {
    id: 'samsung_w27_a17',
    displayName: 'Samsung W27',
    brand: 'samsung',
    manufacturer: 'samsung',
    model: 'SM-W9027',
    device: 'q8q',
    product: 'q8qzc',
    hardware: 'qcom',
    board: 'canoe',
    socModel: 'SM8850',
    socPlatform: 'canoe',
    ramGb: 16,
    storageGb: 1024,
    batteryMah: 4800,
    gpuVendor: 'Qualcomm',
    gpuRenderer: 'Adreno (TM) 840',
    glVersion: 'OpenGL ES 3.2 V@0840.0',
    vulkanVendorId: '0x5143',
    vulkanDeviceId: '0x44008400',
    androidVersion: '17',
    sdkInt: 37,
    firstApiLevel: 37,
    securityPatch: '2026-10-05',
    buildId: 'CP4A.261005.011',
    displayId: 'CP4A.261005.011.W9027ZCU3CZA1',
    incremental: 'W9027ZCU3CZA1',
    fingerprint: 'samsung/q8qzc/q8q:17/CP4A.261005.011/W9027ZCU3CZA1:user/release-keys',
    characteristics: 'phone',
    tier: 'flagship',
    tagline: 'Snapdragon 8 Elite 2 luxury foldable · 16GB/1TB',
  },
  {
    id: 'pixel_9_pro_a16',
    displayName: 'Google Pixel 9 Pro',
    brand: 'google',
    manufacturer: 'Google',
    model: 'Pixel 9 Pro',
    device: 'caiman',
    product: 'caiman',
    socModel: 'Tensor G4',
    ramGb: 16,
    storageGb: 512,
    batteryMah: 4700,
    gpuVendor: 'ARM',
    gpuRenderer: 'Mali-G715',
    glVersion: 'OpenGL ES 3.2 v1.r49p0',
    vulkanVendorId: '0x13B5',
    vulkanDeviceId: '0xb8a20000',
    androidVersion: '16',
    sdkInt: 36,
    buildId: 'CP1A.260505.005',
    displayId: 'CP1A.260505.005',
    incremental: '15081906',
    fingerprint: 'google/caiman/caiman:16/CP1A.260505.005/15081906:user/release-keys',
    characteristics: 'nosdcard',
    tier: 'flagship',
    tagline: 'Clean AOSP flagship · Android 16',
  },
  {
    id: 'pixel_8_pro_a15',
    displayName: 'Google Pixel 8 Pro',
    brand: 'google',
    manufacturer: 'Google',
    model: 'Pixel 8 Pro',
    device: 'husky',
    product: 'husky',
    socModel: 'Tensor G3',
    ramGb: 12,
    storageGb: 256,
    batteryMah: 5050,
    gpuVendor: 'ARM',
    gpuRenderer: 'Mali-G715',
    glVersion: 'OpenGL ES 3.2 v1.r47p0',
    vulkanVendorId: '0x13B5',
    vulkanDeviceId: '0xb8a00000',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'BP1A.250505.005.B1',
    displayId: 'BP1A.250505.005.B1',
    incremental: '13277630',
    fingerprint: 'google/husky/husky:15/BP1A.250505.005.B1/13277630:user/release-keys',
    characteristics: 'nosdcard',
    tier: 'flagship',
    tagline: 'Verified Google Tensor build · Android 15',
  },
  {
    id: 'pixel_7_pro_a15',
    displayName: 'Google Pixel 7 Pro',
    brand: 'google',
    manufacturer: 'Google',
    model: 'Pixel 7 Pro',
    device: 'cheetah',
    product: 'cheetah',
    socModel: 'Tensor G2',
    ramGb: 12,
    storageGb: 256,
    batteryMah: 5000,
    gpuVendor: 'ARM',
    gpuRenderer: 'Mali-G710',
    glVersion: 'OpenGL ES 3.2 v1.r44p0',
    vulkanVendorId: '0x13B5',
    vulkanDeviceId: '0xa8600000',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'BP1A.250505.005.B1',
    displayId: 'BP1A.250505.005.B1',
    incremental: '13277630',
    fingerprint: 'google/cheetah/cheetah:15/BP1A.250505.005.B1/13277630:user/release-keys',
    characteristics: 'nosdcard',
    tier: 'flagship',
    tagline: 'Broad app compatibility · Android 15',
  },
  {
    id: 'galaxy_s25_ultra_a16',
    displayName: 'Samsung Galaxy S25 Ultra',
    brand: 'samsung',
    manufacturer: 'samsung',
    model: 'SM-S938B',
    device: 'pa3q',
    product: 'pa3qxxx',
    socModel: 'SM8750',
    ramGb: 12,
    storageGb: 512,
    batteryMah: 5000,
    gpuVendor: 'Qualcomm',
    gpuRenderer: 'Adreno (TM) 830',
    glVersion: 'OpenGL ES 3.2 V@0800.0',
    vulkanVendorId: '0x5143',
    vulkanDeviceId: '0x43051000',
    androidVersion: '16',
    sdkInt: 36,
    buildId: 'BP4A.251205.006',
    displayId: 'BP4A.251205.006.S938BXXS9CZE1',
    incremental: 'S938BXXS9CZE1',
    fingerprint: 'samsung/pa3qxxx/pa3q:16/BP4A.251205.006/S938BXXS9CZE1_OXM9CZE1:user/release-keys',
    characteristics: 'phone',
    tier: 'flagship',
    tagline: 'Snapdragon 8 Elite flagship · Android 16',
  },
  {
    id: 'galaxy_s24_ultra_a15',
    displayName: 'Samsung Galaxy S24 Ultra',
    brand: 'samsung',
    manufacturer: 'samsung',
    model: 'SM-S928B',
    device: 'e3q',
    product: 'e3qxxx',
    socModel: 'SM8650',
    ramGb: 12,
    storageGb: 512,
    batteryMah: 5000,
    gpuVendor: 'Qualcomm',
    gpuRenderer: 'Adreno (TM) 750',
    glVersion: 'OpenGL ES 3.2 V@0762.0',
    vulkanVendorId: '0x5143',
    vulkanDeviceId: '0x43050a01',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'AP3A.240905.015.A2',
    displayId: 'AP3A.240905.015.A2.S928BXXU4BYD9',
    incremental: 'S928BXXU4BYD9',
    fingerprint: 'samsung/e3qxxx/e3q:15/AP3A.240905.015.A2/S928BXXU4BYD9:user/release-keys',
    characteristics: 'phone',
    tier: 'flagship',
    tagline: 'Global S-Ultra profile · Android 15',
  },
  {
    id: 'galaxy_a55_a15',
    displayName: 'Samsung Galaxy A55 5G',
    brand: 'samsung',
    manufacturer: 'samsung',
    model: 'SM-A556B',
    device: 'a55x',
    product: 'a55xnaeea',
    socModel: 's5e8845',
    ramGb: 8,
    storageGb: 256,
    batteryMah: 5000,
    gpuVendor: 'Samsung',
    gpuRenderer: 'Samsung Xclipse 530',
    glVersion: 'OpenGL ES 3.2',
    vulkanVendorId: '0x144D',
    vulkanDeviceId: '0x73000530',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'AP3A.240905.015.A2',
    displayId: 'AP3A.240905.015.A2.A556BXXU7BYDB',
    incremental: 'A556BXXU7BYDB',
    fingerprint: 'samsung/a55xnaeea/a55x:15/AP3A.240905.015.A2/A556BXXU7BYDB:user/release-keys',
    characteristics: 'phone',
    tier: 'midrange',
    tagline: 'Common everyday consumer profile',
  },
  {
    id: 'rog_phone_9_pro',
    displayName: 'ASUS ROG Phone 9 Pro',
    brand: 'asus',
    manufacturer: 'asus',
    model: 'ASUS_AI2501',
    device: 'AI2501',
    product: 'WW_AI2501',
    socModel: 'SM8750',
    ramGb: 16,
    storageGb: 512,
    batteryMah: 5800,
    gpuVendor: 'Qualcomm',
    gpuRenderer: 'Adreno (TM) 830',
    glVersion: 'OpenGL ES 3.2 V@0800.0',
    vulkanVendorId: '0x5143',
    vulkanDeviceId: '0x43051000',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'AQ3A.240812.002',
    displayId: 'AQ3A.240812.002.35.1810.1810.148',
    incremental: '35.1810.1810.148',
    fingerprint: 'asus/WW_AI2501/AI2501:15/AQ3A.240812.002/35.1810.1810.148:user/release-keys',
    characteristics: 'nosdcard',
    tier: 'gaming',
    tagline: 'High-FPS gaming whitelist profile',
  },
  {
    id: 'redmagic_10_pro',
    displayName: 'Nubia RedMagic 10 Pro',
    brand: 'nubia',
    manufacturer: 'nubia',
    model: 'NX789J',
    device: 'NX789J',
    product: 'NX789J',
    socModel: 'SM8750',
    ramGb: 16,
    storageGb: 512,
    batteryMah: 7050,
    gpuVendor: 'Qualcomm',
    gpuRenderer: 'Adreno (TM) 830',
    glVersion: 'OpenGL ES 3.2 V@0800.0',
    vulkanVendorId: '0x5143',
    vulkanDeviceId: '0x43051000',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'AQ3A.240812.002',
    displayId: 'RedMagicOS10.0.14_NX789J',
    incremental: '20250218.141022',
    fingerprint: 'nubia/NX789J/NX789J:15/AQ3A.240812.002/20250218.141022:user/release-keys',
    characteristics: 'nosdcard',
    tier: 'gaming',
    tagline: '120Hz/144Hz esports gaming profile',
  },
  {
    id: 'iqoo_13',
    displayName: 'iQOO 13',
    brand: 'vivo',
    manufacturer: 'vivo',
    model: 'V2408A',
    device: 'PD2408',
    product: 'PD2408',
    socModel: 'SM8750',
    ramGb: 16,
    storageGb: 512,
    batteryMah: 6150,
    gpuVendor: 'Qualcomm',
    gpuRenderer: 'Adreno (TM) 830',
    glVersion: 'OpenGL ES 3.2 V@0800.0',
    vulkanVendorId: '0x5143',
    vulkanDeviceId: '0x43051000',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'AP3A.240905.015.A2',
    displayId: 'PD2408_A_15.0.16.8.W10',
    incremental: 'compiler02191024',
    fingerprint: 'vivo/PD2408/PD2408:15/AP3A.240905.015.A2/compiler02191024:user/release-keys',
    characteristics: 'default',
    tier: 'gaming',
    tagline: 'Ultra-frame gaming profile · Snapdragon 8 Elite',
  },
  {
    id: 'oneplus_13',
    displayName: 'OnePlus 13',
    brand: 'OnePlus',
    manufacturer: 'OnePlus',
    model: 'CPH2653',
    device: 'OP5D0DL1',
    product: 'CPH2653EEA',
    socModel: 'SM8750',
    ramGb: 16,
    storageGb: 512,
    batteryMah: 6000,
    gpuVendor: 'Qualcomm',
    gpuRenderer: 'Adreno (TM) 830',
    glVersion: 'OpenGL ES 3.2 V@0800.0',
    vulkanVendorId: '0x5143',
    vulkanDeviceId: '0x43051000',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'AP3A.240617.008',
    displayId: 'CPH2653_15.0.0.405(EX01)',
    incremental: 'U.1c3b7a1-12f8-1',
    fingerprint:
      'OnePlus/CPH2653EEA/OP5D0DL1:15/AP3A.240617.008/U.1c3b7a1-12f8-1:user/release-keys',
    characteristics: 'nosdcard',
    tier: 'flagship',
    tagline: 'OxygenOS global flagship · Android 15',
  },
  {
    id: 'xiaomi_15_ultra',
    displayName: 'Xiaomi 15 Ultra',
    brand: 'Xiaomi',
    manufacturer: 'Xiaomi',
    model: '25010PN30G',
    device: 'xuanyuan',
    product: 'xuanyuan_global',
    socModel: 'SM8750',
    ramGb: 16,
    storageGb: 512,
    batteryMah: 6000,
    gpuVendor: 'Qualcomm',
    gpuRenderer: 'Adreno (TM) 830',
    glVersion: 'OpenGL ES 3.2 V@0800.0',
    vulkanVendorId: '0x5143',
    vulkanDeviceId: '0x43051000',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'AQ3A.240812.002',
    displayId: 'OS2.0.104.0.VOAMIXM',
    incremental: 'OS2.0.104.0.VOAMIXM',
    fingerprint:
      'Xiaomi/xuanyuan_global/xuanyuan:15/AQ3A.240812.002/OS2.0.104.0.VOAMIXM:user/release-keys',
    characteristics: 'nosdcard',
    tier: 'flagship',
    tagline: 'HyperOS 2 global flagship · Android 15',
  },
  {
    id: 'xiaomi_14_ultra',
    displayName: 'Xiaomi 14 Ultra',
    brand: 'Xiaomi',
    manufacturer: 'Xiaomi',
    model: '24030PN60G',
    device: 'aurora',
    product: 'aurora_global',
    socModel: 'SM8650',
    ramGb: 16,
    storageGb: 512,
    batteryMah: 5000,
    gpuVendor: 'Qualcomm',
    gpuRenderer: 'Adreno (TM) 750',
    glVersion: 'OpenGL ES 3.2 V@0762.0',
    vulkanVendorId: '0x5143',
    vulkanDeviceId: '0x43050a01',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'AQ3A.240627.003',
    displayId: 'OS2.0.6.0.VNAMIXM',
    incremental: 'OS2.0.6.0.VNAMIXM',
    fingerprint:
      'Xiaomi/aurora_global/aurora:15/AQ3A.240627.003/OS2.0.6.0.VNAMIXM:user/release-keys',
    characteristics: 'nosdcard',
    tier: 'flagship',
    tagline: 'Snapdragon 8 Gen 3 camera flagship',
  },
  {
    id: 'sony_xperia_1_vi',
    displayName: 'Sony Xperia 1 VI',
    brand: 'Sony',
    manufacturer: 'Sony',
    model: 'XQ-EC54',
    device: 'XQ-EC54',
    product: 'XQ-EC54_EEA',
    socModel: 'SM8650',
    ramGb: 12,
    storageGb: 256,
    batteryMah: 5000,
    gpuVendor: 'Qualcomm',
    gpuRenderer: 'Adreno (TM) 750',
    glVersion: 'OpenGL ES 3.2 V@0762.0',
    vulkanVendorId: '0x5143',
    vulkanDeviceId: '0x43050a01',
    androidVersion: '15',
    sdkInt: 35,
    buildId: '69.1.A.2.160',
    displayId: '69.1.A.2.160',
    incremental: '069001A002016002700626402',
    fingerprint:
      'Sony/XQ-EC54_EEA/XQ-EC54:15/69.1.A.2.160/069001A002016002700626402:user/release-keys',
    characteristics: 'default',
    tier: 'flagship',
    tagline: 'Clean Sony stock profile',
  },
  {
    id: 'nothing_phone_2',
    displayName: 'Nothing Phone (2)',
    brand: 'Nothing',
    manufacturer: 'Nothing',
    model: 'A065',
    device: 'Pong',
    product: 'PongEEA',
    socModel: 'SM8475',
    ramGb: 12,
    storageGb: 256,
    batteryMah: 4700,
    gpuVendor: 'Qualcomm',
    gpuRenderer: 'Adreno (TM) 730',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'AP3A.240905.015.A2',
    displayId: 'Pong-V3.0-250114-1820-EEA',
    incremental: '2501141820',
    fingerprint: 'Nothing/PongEEA/Pong:15/AP3A.240905.015.A2/2501141820:user/release-keys',
    characteristics: 'nosdcard',
    tier: 'midrange',
    tagline: 'Minimalist Nothing OS 3.0 profile',
  },
  {
    id: 'moto_edge_50_ultra',
    displayName: 'Motorola Edge 50 Ultra',
    brand: 'motorola',
    manufacturer: 'motorola',
    model: 'motorola edge 50 ultra',
    device: 'eqs',
    product: 'eqs_g',
    socModel: 'SM8635',
    ramGb: 16,
    storageGb: 512,
    batteryMah: 4500,
    gpuVendor: 'Qualcomm',
    gpuRenderer: 'Adreno (TM) 735',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'V1UX35H.71-22-4',
    displayId: 'V1UX35H.71-22-4',
    incremental: '8f6d1b',
    fingerprint: 'motorola/eqs_g/eqs:15/V1UX35H.71-22-4/8f6d1b:user/release-keys',
    characteristics: 'nosdcard',
    tier: 'midrange',
    tagline: 'Near-stock Motorola Hello UI build',
  },
  {
    id: 'vivo_x200_pro',
    displayName: 'vivo X200 Pro',
    brand: 'vivo',
    manufacturer: 'vivo',
    model: 'V2413',
    device: 'PD2405F_EX',
    product: 'PD2405F_EX',
    socModel: 'MT6991',
    ramGb: 16,
    storageGb: 512,
    batteryMah: 6000,
    gpuVendor: 'ARM',
    gpuRenderer: 'Immortalis-G925 MC12',
    glVersion: 'OpenGL ES 3.2 v1.r51p0',
    vulkanVendorId: '0x13B5',
    vulkanDeviceId: '0xc86b0000',
    androidVersion: '15',
    sdkInt: 35,
    buildId: 'AP3A.240905.015.A2',
    displayId: 'PD2405F_EX_A_15.0.10.12.W30',
    incremental: 'eng.compil.20250211.112014',
    fingerprint:
      'vivo/PD2405F_EX/PD2405F_EX:15/AP3A.240905.015.A2/eng.compil.20250211.112014:user/release-keys',
    characteristics: 'default',
    tier: 'flagship',
    tagline: 'Dimensity 9400 flagship profile',
  },
]

export function getOfflinePresetBrands(): string[] {
  const set = new Set<string>()
  for (const p of OFFLINE_DEVICE_PRESETS) {
    set.add(p.manufacturer)
  }
  return Array.from(set).sort((a, b) => a.localeCompare(b))
}

function inferHardwareSpec(preset: OfflineDevicePreset): {
  hardware: string
  board: string
  socPlatform: string
  securityPatch: string
  firstApiLevel: number
  dpi: number
} {
  const b = preset.brand.toLowerCase()
  const soc = preset.socModel.toLowerCase()
  let hardware = preset.hardware || 'qcom'
  let board = preset.board || preset.device
  let socPlatform = preset.socPlatform || 'pineapple'
  let dpi = preset.dpi || 480

  if (b === 'google') {
    hardware = preset.hardware || preset.device
    board = preset.board || preset.device
    socPlatform = soc.includes('g6')
      ? 'laguna'
      : soc.includes('g4')
        ? 'zumapro'
        : soc.includes('g3')
          ? 'zuma'
          : 'gs201'
  } else if (soc.includes('mt6991')) {
    hardware = preset.hardware || 'mt6991'
    board = preset.board || preset.device
    socPlatform = 'mt6991'
  } else if (soc.includes('s5e8845')) {
    hardware = preset.hardware || 's5e8845'
    board = preset.board || 's5e8845'
    socPlatform = 's5e8845'
    dpi = 450
  } else if (soc.includes('8850')) {
    socPlatform = 'canoe'
  } else if (soc.includes('8750')) {
    socPlatform = 'sun'
  } else if (soc.includes('8650') || soc.includes('8635')) {
    socPlatform = 'pineapple'
  } else if (soc.includes('8475')) {
    socPlatform = 'taro'
  }

  return {
    hardware,
    board,
    socPlatform,
    securityPatch: preset.securityPatch || '2025-11-05',
    firstApiLevel: preset.firstApiLevel || Math.max(31, preset.sdkInt - 1),
    dpi,
  }
}

export function presetToTemplate(preset: OfflineDevicePreset): Template {
  const hw = inferHardwareSpec(preset)
  return {
    manufacturer: preset.manufacturer,
    brand: preset.brand,
    model: preset.model,
    device: preset.device,
    name: preset.product,
    product: preset.product,
    hardware: hw.hardware,
    board: hw.board,
    soc_model: preset.socModel,
    soc_platform: hw.socPlatform,
    marketname: preset.displayName,
    android_version: preset.androidVersion,
    sdk_int: preset.sdkInt,
    first_api_level: hw.firstApiLevel,
    security_patch: hw.securityPatch,
    dpi: hw.dpi,
    ram_gb: preset.ramGb,
    storage_gb: preset.storageGb,
    battery_mah: preset.batteryMah,
    gpu_vendor: preset.gpuVendor,
    gpu_renderer: preset.gpuRenderer,
    gl_version: preset.glVersion,
    vulkan_vendor_id: preset.vulkanVendorId,
    vulkan_device_id: preset.vulkanDeviceId,
    build_id: preset.buildId,
    display_id: preset.displayId,
    incremental: preset.incremental,
    fingerprint: preset.fingerprint,
    vendor_fingerprint: preset.fingerprint,
    characteristics: preset.characteristics,
    description: preset.tagline,
    author: 'HollowX Vault',
    packages: [],
  }
}

function randomByte(): number {
  if (
    typeof globalThis.crypto !== 'undefined' &&
    typeof globalThis.crypto.getRandomValues === 'function'
  ) {
    const arr = new Uint8Array(1)
    globalThis.crypto.getRandomValues(arr)
    return arr[0]
  }
  return Math.floor(Math.random() * 256)
}

export function generateRandomHex(length = 16): string {
  const bytes = Math.ceil(length / 2)
  let out = ''
  for (let i = 0; i < bytes; i += 1) {
    out += randomByte().toString(16).padStart(2, '0')
  }
  return out.slice(0, length)
}

export function generateRandomSerial(): string {
  const chars = '0123456789ABCDEFGHJKLMNPQRSTUVWXYZ'
  const out: string[] = []
  for (let i = 0; i < 12; i += 1) {
    out.push(chars[randomByte() % chars.length])
  }
  return out.join('')
}

export function generateRandomBootId(): string {
  const bytes = new Uint8Array(16)
  for (let i = 0; i < 16; i += 1) bytes[i] = randomByte()
  bytes[6] = (bytes[6] & 0x0f) | 0x40
  bytes[8] = (bytes[8] & 0x3f) | 0x80
  const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('')
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`
}

export function generateRandomWifiMac(): string {
  const bytes = [
    (randomByte() & 0xfc) | 0x02, // unicast locally administered
    randomByte(),
    randomByte(),
    randomByte(),
    randomByte(),
    randomByte(),
  ]
  return bytes.map((b) => b.toString(16).padStart(2, '0')).join(':')
}

export function generateRandomImei(): string {
  const digits = [3, 5]
  for (let i = 0; i < 12; i += 1) digits.push(randomByte() % 10)
  let sum = 0
  for (let i = 0; i < 14; i += 1) {
    let d = digits[i]
    if (i % 2 === 1) {
      d *= 2
      if (d > 9) d -= 9
    }
    sum += d
  }
  const check = (10 - (sum % 10)) % 10
  digits.push(check)
  return digits.join('')
}

export function hasGeneratorTokens(value?: string): boolean {
  return Boolean(value && value.includes('${RANDOM_'))
}

export function freezeGeneratorTokens(input: string): string {
  let out = input
  out = out.replace(/\$\{RANDOM_SERIAL\}/g, () => generateRandomSerial())
  out = out.replace(/\$\{RANDOM_MAC\}/g, () => generateRandomWifiMac())
  out = out.replace(/\$\{RANDOM_UUID\}/g, () => generateRandomBootId())
  out = out.replace(/\$\{RANDOM_IMEI\}/g, () => generateRandomImei())
  out = out.replace(/\$\{RANDOM_HEX(?::(\d+))?\}/g, (_m, n) => {
    const len = n ? Math.max(4, Math.min(64, parseInt(n, 10) || 16)) : 16
    return generateRandomHex(len)
  })
  return out
}

export function pickRandomPreset(tier?: PresetTier | 'all'): OfflineDevicePreset {
  const pool =
    tier && tier !== 'all'
      ? OFFLINE_DEVICE_PRESETS.filter((p) => p.tier === tier)
      : OFFLINE_DEVICE_PRESETS
  const list = pool.length > 0 ? pool : OFFLINE_DEVICE_PRESETS
  const idx = Math.floor(Math.random() * list.length)
  return list[idx]
}

export function generateRandomSsaid(): string {
  return generateRandomHex(16)
}

export function isValidSsaid(val: string): boolean {
  return /^[0-9a-f]{16}$/i.test(val.trim())
}
