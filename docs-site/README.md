# Kasway Docs (Docus v5)

Bilingual documentation site served at https://docs.kasway.xyz.

## Adding a new language

1. Add translations under `content/<locale>/`.
2. Translate **every** `mermaid` diagram block inside `content/<locale>/**/*.md`.
3. Add `<locale>` to `i18n.locales` in `docs-site/nuxt.config.ts`.
4. Add UI labels for `<locale>` in `docs-site/app/components/content/MermaidDiagram.vue` (`LABELS`) and `ProsePre.vue` (`copyLabel`).
5. Run `pnpm generate` inside `docs-site/` to verify.
