import { defineConfig } from 'vitest/config'
import react from '@vitejs/plugin-react'
import path from 'path'
import wasm from 'vite-plugin-wasm'
import topLevelAwait from 'vite-plugin-top-level-await'
import { moduleRegistry } from './src/modules/buildConfig'
import { MODULE_BUILDS } from './modules.config'

const moduleTests = MODULE_BUILDS.map(
  ({ root }) => `${path.relative(__dirname, root)}/src/**/*.{test,spec}.{ts,tsx}`,
)

export default defineConfig({
  plugins: [moduleRegistry(MODULE_BUILDS), react(), wasm(), topLevelAwait()],
  test: {
    globals: true,
    environment: 'jsdom',
    setupFiles: ['./src/test/setup.ts'],
    include: ['src/**/*.{test,spec}.{ts,tsx}', ...moduleTests, '../handbook/src/**/*.test.mjs'],
    exclude: ['node_modules', 'dist'],
    css: true,
    coverage: {
      provider: 'v8',
      reporter: ['text', 'json', 'html'],
      include: ['src/**/*.{ts,tsx}'],
      exclude: [
        'src/test/**',
        'src/routes/**',
        '**/*.d.ts',
        'src/routeTree.gen.ts',
        'src/routeTree.selection.gen.ts',
      ],
    },
  },
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
      'virtual:pwa-register/react': path.resolve(__dirname, './src/test/mocks/pwaRegister.ts'),
    },
  },
})
