import { defineConfig } from "vite";

export default defineConfig({
  // Relative asset URLs: the same bundle loads from a webview URI and file://.
  base: "./",
  esbuild: { jsx: "automatic" },
  build: { outDir: "dist", emptyOutDir: true },
});
