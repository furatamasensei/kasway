import tailwindcss from "@tailwindcss/vite";
import vue from "@vitejs/plugin-vue";
import { defineConfig } from "vite";
import { resolve } from "node:path";

export default defineConfig(({ isSsrBuild }) => ({
  plugins: [
    tailwindcss(),
    vue({
      template: {
        transformAssetUrls: false,
      },
    }),
  ],
  resolve: {
    alias: {
      "@": resolve(__dirname, "resources/js"),
    },
  },
  publicDir: false,
  build: isSsrBuild
    ? {
        ssr: "resources/js/ssr.ts",
        outDir: "bootstrap/ssr",
        emptyOutDir: true,
        rollupOptions: {
          output: {
            entryFileNames: "app.js",
          },
        },
      }
    : {
        outDir: "public/build",
        emptyOutDir: true,
        manifest: true,
        rollupOptions: {
          input: ["resources/js/app.ts", "resources/css/app.css"],
        },
      },
}));
