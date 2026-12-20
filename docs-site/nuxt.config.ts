export default defineNuxtConfig({
  extends: ["docus"],
  modules: ["@nuxtjs/i18n"],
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
