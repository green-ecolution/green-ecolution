import { defineConfig, type Plugin } from 'vite'
import react, { reactCompilerPreset } from '@vitejs/plugin-react'
import babel from '@rolldown/plugin-babel'
import tailwindcss from '@tailwindcss/vite'
import path from 'path'
import tanstackRouter from '@tanstack/router-plugin/vite'
import { rootRoute } from '@tanstack/virtual-file-routes'
import basicSsl from '@vitejs/plugin-basic-ssl'
import { VitePWA } from 'vite-plugin-pwa'
import wasm from 'vite-plugin-wasm'
import topLevelAwait from 'vite-plugin-top-level-await'
import { handbook } from '../handbook/src/vite-plugin.mjs'
import { navigateFallbackDenylist } from './src/lib/pwaNavigateFallback'
import { moduleRegistry, moduleRouteNodes } from './src/modules/buildConfig'
import { MODULE_BUILDS } from './modules.config'

const useTraefik = !!process.env.USE_TRAEFIK

// The committed routeTree.gen.ts always holds every module. A selection gets its own
// git-ignored tree, which the build resolves in place of `@/routeTree.gen`.
const ROUTE_TREE_FOR_SELECTION =
  process.env.GE_MODULES === undefined
    ? undefined
    : path.resolve(import.meta.dirname, 'src/routeTree.selection.gen.ts')

// Replace Vite's "Local: localhost:5173" banner with the Traefik URL so the
// dev URL the user should actually open stays visible after Vite starts.
function publicDevUrlBanner(): Plugin {
  return {
    name: 'gec:public-dev-url-banner',
    configureServer(server) {
      const url = process.env.PUBLIC_DEV_URL ?? 'http://localhost:3000'
      const cyan = (s: string) => `\x1b[36m${s}\x1b[0m`
      const bold = (s: string) => `\x1b[1m${s}\x1b[0m`
      const dim = (s: string) => `\x1b[2m${s}\x1b[0m`
      server.printUrls = () => {
        process.stdout.write(
          `\n  ${cyan('➜')}  ${bold('Dev environment')}: ${cyan(url)}\n` +
            `     ${dim('proxied via Traefik (backend :3030, vite :5173)')}\n\n`,
        )
      }
    },
  }
}

//
// https://vitejs.dev/config/
export default defineConfig({
  clearScreen: !useTraefik,
  plugins: [
    tanstackRouter({
      target: 'react',
      autoCodeSplitting: true,
      quoteStyle: 'single',
      ...(ROUTE_TREE_FOR_SELECTION && { generatedRouteTree: ROUTE_TREE_FOR_SELECTION }),
      // Tests sit next to the routes they cover and export no Route.
      routeFileIgnorePattern: '\\.(test|spec)\\.[jt]sx?$',
      virtualRouteConfig: rootRoute(
        '__root.tsx',
        moduleRouteNodes(path.resolve(import.meta.dirname, 'src/routes'), MODULE_BUILDS),
      ),
    }),
    moduleRegistry(MODULE_BUILDS),
    tailwindcss(),
    react(),
    babel({ presets: [reactCompilerPreset()] }),
    ...(!useTraefik ? [basicSsl()] : []),
    ...(useTraefik ? [publicDevUrlBanner()] : []),
    wasm(),
    topLevelAwait(),
    handbook(),
    VitePWA({
      registerType: 'prompt',
      includeAssets: ['images/favicons/favicon.svg', 'images/favicons/apple-touch-icon.png'],
      manifest: false,
      workbox: {
        globPatterns: ['**/*.{js,css,html,ico,png,svg,woff2,wasm}'],
        // Handbook screenshots must not enter the precache: they would add their
        // full weight to every install. They are runtime-cached on first read.
        globIgnores: ['**/assets/handbook/**'],
        navigateFallbackDenylist,
        runtimeCaching: [
          {
            urlPattern: /\/assets\/handbook\/.*\.png$/,
            handler: 'CacheFirst',
            options: {
              cacheName: 'handbook-images',
              expiration: { maxEntries: 80 },
            },
          },
        ],
      },
      devOptions: {
        enabled: false,
      },
    }),
  ],
  server: {
    host: true,
    allowedHosts: true,
    proxy: {
      ...(useTraefik
        ? {
            '/api': {
              target: `http://localhost:3030`,
              changeOrigin: true,
              ws: true,
            },
          }
        : {
            '/api-local': {
              target: `http://localhost:3030`,
              changeOrigin: true,
              rewrite: (path) => path.replace(/^\/api-local/, '/api'),
              ws: true,
            },
          }),
      '/api-stage': {
        target: 'https://app.stage.green-ecolution.de',
        changeOrigin: true,
        rewrite: (path) => path.replace(/^\/api-stage/, '/api'),
        ws: true,
      },
    },
  },
  // `just run-prod` serves the production build behind Traefik on 5173 (the
  // port the dev-services router expects); host/allowedHosts let the docker
  // Traefik reach it via host.docker.internal.
  preview: {
    host: true,
    allowedHosts: true,
    port: 5173,
    strictPort: true,
  },
  define: {
    // eslint-disable-next-line @typescript-eslint/prefer-nullish-coalescing -- empty string must fall back to npm_package_version
    __APP_VERSION__: JSON.stringify(process.env.APP_VERSION || process.env.npm_package_version),
    __APP_BUILD_TIME__: JSON.stringify(new Date().toISOString().slice(0, 10).replace(/-/g, '')),
  },
  build: {
    target: 'esnext',
    // maplibre-gl ships as a single ~1 MB module that cannot be split further;
    // it is lazy-loaded on the map routes. Sits just above that baseline so the
    // warning still catches anything larger.
    chunkSizeWarningLimit: 1100,
    rolldownOptions: {
      // Build-performance profiling only, nothing actionable in this project.
      checks: { pluginTimings: false },
      output: {
        codeSplitting: {
          groups: [
            { name: 'domain-wasm', test: /[\\/]domain-wasm[\\/]/ },
            { name: 'maplibre', test: /maplibre-gl/ },
            {
              name: 'react-vendor',
              test: /[\\/]node_modules[\\/](react|react-dom|scheduler)[\\/]/,
            },
          ],
        },
        assetFileNames: (info) =>
          info.originalFileNames?.some((file) => file.includes('handbook/images/'))
            ? 'assets/handbook/[name]-[hash][extname]'
            : 'assets/[name]-[hash][extname]',
      },
    },
  },
  resolve: {
    alias: [
      ...(ROUTE_TREE_FOR_SELECTION
        ? [{ find: /^@\/routeTree\.gen$/, replacement: ROUTE_TREE_FOR_SELECTION }]
        : []),
      { find: '@', replacement: path.resolve(import.meta.dirname, './src') },
    ],
  },
})
