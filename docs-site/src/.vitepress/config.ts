import { defineConfig } from "vitepress";
import sidebars from "./sidebar.generated.json" with { type: "json" };

export default defineConfig({
  title: "Kasway Docs",
  description: "Documentation for Kasway non-custodial commerce payments on Kaspa.",
  cleanUrls: true,
  appearance: "dark",
  head: [
    ["link", { rel: "icon", href: "https://kasway.xyz/favicon.ico" }],
  ],
  themeConfig: {
    search: {
      provider: "local",
    },
    nav: [
      { text: "Getting Started", link: "/en/getting-started/introduction" },
      { text: "API Reference", link: "https://api-sandbox.kasway.xyz/docs" },
      { text: "Kasway", link: "https://kasway.xyz" },
    ],
    socialLinks: [
      { icon: "github", link: "https://github.com/furatamasensei/kasway" },
    ],
    outline: {
      level: [2, 3],
      label: "On this page",
    },
  },
  locales: {
    en: {
      label: "English",
      lang: "en-US",
      link: "/en/getting-started/introduction",
      themeConfig: {
        sidebar: sidebars["/en/"],
      },
    },
    id: {
      label: "Bahasa Indonesia",
      lang: "id-ID",
      link: "/id/getting-started/introduction",
      themeConfig: {
        sidebar: sidebars["/id/"],
      },
    },
  },
});
