import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";
import adapter from "@sveltejs/adapter-static";
// @ts-expect-error type error without @types/node package
import process from "node:process";
const host = process.env.TAURI_DEV_HOST;

// Tauri no tiene servidor Node para SSR: usamos adapter-static con fallback
// a index.html para modo SPA. En SvelteKit 3 la configuración vive en el
// plugin `sveltekit()` (svelte.config.js ya no se soporta).
// https://v2.tauri.app/start/frontend/sveltekit/
export default defineConfig(async () => ({
  plugins: [
    sveltekit({
      adapter: adapter({
        fallback: "index.html",
      }),
    }),
  ],

  // Opciones de Vite para Tauri (solo en `tauri dev` / `tauri build`)
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || "127.0.0.1",
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}));
