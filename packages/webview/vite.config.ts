import { defineConfig } from "vite";

export default defineConfig({
  // Relative asset URLs: the same bundle loads from a webview URI and file://.
  base: "./",
  esbuild: { jsx: "automatic" },
  build: {
    outDir: "dist",
    emptyOutDir: true,
    // One bundle is required by the nonce-only CSP, so the usual 500 kB warning
    // would fire for Pixi's single 845 kB chunk.
    chunkSizeWarningLimit: 1000,
    rolldownOptions: { output: { codeSplitting: false } },
  },
});
