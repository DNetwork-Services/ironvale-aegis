import { defineConfig } from "vite";
import { viteSingleFile } from "vite-plugin-singlefile";

// Builds one self-contained page into ../docs, which GitHub Pages serves.
export default defineConfig({
  base: "./",
  plugins: [viteSingleFile()],
  build: { outDir: "../docs", emptyOutDir: false },
});
