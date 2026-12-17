import { fileURLToPath, URL } from 'node:url'
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import ui from '@nuxt/ui/vite'

// Nuxt UI theme: mirrors cooltea's Parchment config
// (`packages/components/app/app.config.ts`). The matching palette tokens and
// light/dark semantic values live in `src/assets/css/theme.css`.
export default defineConfig({
  plugins: [
    vue(),
    ui({
      // The Parchment theme has a dark preference, and this window has no theme
      // switcher. Pin the dark class in index.html instead of using the VueUse
      // color-mode integration (which would follow the host OS theme).
      colorMode: false,
      icon: {
        mode: 'svg',
        clientBundle: {
          scan: true,
        },
      },
      ui: {
        colors: {
          primary: 'clay',
          // Cooltea registers `parchment` in theme.css rather than using a stock
          // Tailwind neutral; Nuxt UI's runtime supports custom neutral palettes.
          neutral: 'parchment' as never,
        },
      },
    }),
  ],
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
  },
  server: {
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
  },
  clearScreen: false,
})
