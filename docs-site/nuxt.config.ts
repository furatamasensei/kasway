export default defineNuxtConfig({
  extends: ["docus"],
  modules: ["@nuxtjs/i18n"],
  css: ["~/assets/css/main.css"],
  content: {
    build: {
      markdown: {
        highlight: {
          langs: [
            "rust",
            "go",
            "dart",
            "ts",
            "typescript",
            "js",
            "javascript",
            "json",
            "bash",
            "shell",
            "yaml",
            "toml",
            "sql",
            "html",
            "css",
            "vue",
            "diff",
          ],
        },
      },
    },
  },
  app: {
    head: {
      link: [
        { rel: "preconnect", href: "https://fonts.googleapis.com" },
        { rel: "preconnect", href: "https://fonts.gstatic.com", crossorigin: "" },
        {
          rel: "stylesheet",
          href: "https://fonts.googleapis.com/css2?family=Inter:wght@100;200;300;400;500;600;700&family=Plus+Jakarta+Sans:wght@400;500;600&family=Quantico:wght@400;700&display=swap",
        },
      ],
    },
  },
  site: {
    name: "Kasway Docs",
    url: "https://docs.kasway.xyz",
  },
  i18n: {
    defaultLocale: "en",
    strategy: "prefix",
    locales: [
      { code: "en", name: "English", language: "en-US" },
      { code: "id", name: "Bahasa Indonesia", language: "id-ID" },
    ],
  },
  nitro: {
    prerender: {
      crawlLinks: true,
      routes: [
        "/en",
        "/id",
        "/en/getting-started/introduction",
        "/id/getting-started/introduction",
      ],
    },
  },
});
