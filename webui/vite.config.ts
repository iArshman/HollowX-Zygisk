// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2025-2026 Seyud
// Device Faker: https://github.com/Seyud/device_faker

import { defineConfig, type Plugin } from 'vite'
import vue from '@vitejs/plugin-vue'
import { resolve } from 'path'

const excludeDevMockDataPlugin: Plugin = {
  name: 'exclude-dev-mock-data',
  apply: 'build',
  enforce: 'pre',
  resolveId(source) {
    if (
      source === './mockData' ||
      source === '../utils/mockData' ||
      source.endsWith('/utils/mockData') ||
      source.endsWith('/utils/mockData.ts')
    ) {
      return '\0hollowx-empty-mock-data'
    }
    return null
  },
  load(id) {
    if (id === '\0hollowx-empty-mock-data' || id.endsWith('/src/utils/mockData.ts')) {
      return [
        'export const mockConfig = ""',
        'export const mockModuleProp = ""',
        'export const mockInstalledApps = []',
        'export const mockDevConfig = {}',
        'export const mockHardwareInfo = {}',
        'export const mockSsaidState = {}',
      ].join('\n')
    }
    return null
  },
}

export default defineConfig({
  base: './',
  plugins: [vue(), excludeDevMockDataPlugin],
  resolve: {
    alias: {
      '@': resolve(import.meta.dirname, 'src'),
    },
  },
  build: {
    outDir: '../module/webroot',
    emptyOutDir: true, // 清空目录，避免旧文件堆积
    assetsDir: 'assets',
  },
  server: {
    port: 3000,
    host: true,
  },
})
