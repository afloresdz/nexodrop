import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";
import { viteSingleFile } from "vite-plugin-singlefile";

// `--mode demo` genera un único HTML con dispositivos simulados, sin Tauri.
export default defineConfig(({ mode }) => ({
  plugins: [svelte(), ...(mode === "demo" ? [viteSingleFile()] : [])],
  clearScreen: false,
  server: { port: 5199, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
  build: {
    target: ["es2022", "safari16"],
    outDir: mode === "demo" ? "dist-demo" : "dist",
    assetsInlineLimit: mode === "demo" ? 1e8 : 0,
  },
}));
