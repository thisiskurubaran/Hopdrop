import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import { parts } from "./src/parts.js";

// GitHub Pages serves the site from a folder named after the repository.
const base = "/Hopdrop/";
const page = (path) => new URL(path, import.meta.url).pathname;

export default defineConfig(({ isSsrBuild }) => ({
  base,
  plugins: [react(), parts(base)],
  build: isSsrBuild
    ? {}
    : {
        rollupOptions: {
          // Keep the notices of GSAP and the others.
          output: { comments: { legal: true } },
          input: [
            "index.html",
            "404.html",
            "downloads/index.html",
            "test/index.html",
            "privacy/index.html",
            "terms/index.html",
            "support/index.html",
            "changelog/index.html",
            "licenses/index.html",
          ].map(page),
        },
      },
}));
