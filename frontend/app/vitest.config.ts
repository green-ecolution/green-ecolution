import type { Plugin } from 'vite'
import { defineConfig } from 'vitest/config'
import { tanstackRouterGenerator } from '@tanstack/router-plugin/vite'
import react from '@vitejs/plugin-react'
import path from 'path'
import wasm from 'vite-plugin-wasm'
import topLevelAwait from 'vite-plugin-top-level-await'
import { moduleRegistry } from './src/modules/buildConfig'
import { MODULE_BUILDS } from './modules.config'
import { routeTreeAliases, routerConfig, selectionRouteTree } from './routeTree.config'

const selectionTree = selectionRouteTree(process.env.GE_MODULES)

// vite-plugin-wasm inlines the binary only when it sees a plugin named exactly
// "vitest", which Vitest 5 no longer registers; otherwise the glue fetches the
// .wasm by a dev-server URL that Node cannot load.
const wasmInlined = (): Plugin => {
  const plugin = wasm() as Plugin & {
    load: (id: string, options?: { ssr?: boolean }) => Promise<string | undefined>
  }
  return { ...plugin, load: (id, options) => plugin.load(id, { ...options, ssr: true }) }
}

const moduleTests = MODULE_BUILDS.map(
  ({ root }) => `${path.relative(__dirname, root)}/src/**/*.{test,spec}.{ts,tsx}`,
)

export default defineConfig({
  plugins: [
    // Only a selection regenerates its tree; the committed tree stays the full build's.
    ...(selectionTree ? [tanstackRouterGenerator(routerConfig(MODULE_BUILDS, selectionTree))] : []),
    moduleRegistry(MODULE_BUILDS),
    react(),
    wasmInlined(),
    topLevelAwait(),
  ],
  test: {
    globals: true,
    environment: 'jsdom',
    setupFiles: ['./src/test/setup.ts'],
    include: [
      'src/**/*.{test,spec}.{ts,tsx}',
      '../packages/module-kit/src/**/*.{test,spec}.{ts,tsx}',
      ...moduleTests,
      '../handbook/src/**/*.test.mjs',
    ],
    exclude: ['node_modules', 'dist'],
    css: true,
    coverage: {
      provider: 'v8',
      reporter: ['text', 'json', 'html'],
      include: ['src/**/*.{ts,tsx}', '../packages/module-kit/src/**/*.{ts,tsx}'],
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
    alias: [
      ...routeTreeAliases(selectionTree),
      { find: '@', replacement: path.resolve(__dirname, './src') },
      {
        find: 'virtual:pwa-register/react',
        replacement: path.resolve(__dirname, './src/test/mocks/pwaRegister.ts'),
      },
    ],
  },
})
