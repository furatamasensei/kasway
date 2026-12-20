# Kasway Marketing Site & Docs (Inertia + Vue 3 + SSR) Design

Date: 2026-12-20
Status: Draft (awaiting approval)

## Intent & Why

Bring the marketing site, blog, and bilingual documentation (`en` / `id`) from `furatamasensei/kasway-v2` (Nuxt 4) into this `laravel-rust` monorepo using **Inertia + Vue 3 + SSR** (`INERTIA_SSR=true`, `node bootstrap/ssr/app.js`) so everything ships from one repository with full server-rendered HTML for SEO.

## Goals

- Port **all marketing pages** from `kasway-v2`:
  - `/` (home), `/pricing`, `/developer`, `/community`, `/resources`, `/support`, `/terms`, `/privacy`, `/access`, `/maintenance`
  - `/products`, `/products/checkout`, `/products/payment-links`, `/products/pos`, `/products/kpr1-wallet`
  - `/blog` and `/blog/{slug}` (3 posts from `content/blog/*.md`)
- Port **all bilingual docs** from `kasway-v2`:
  - `content/en/` (40 Markdown files) served at `/en/{*slug}`
  - `content/id/` (40 Markdown files) served at `/id/{*slug}`
  - Sidebar navigation tree, table of contents, prev/next links, language switcher (`en` ↔ `id`), and clean SEO `<Head>` tags (`title`, `description`, Open Graph).
- Move existing Scalar API reference route from `/docs` → `/api-reference`, and redirect `/docs` → `/en/getting-started/introduction`.
- Enable full **Inertia SSR** via `laravel-rust` 0.4.0's built-in Inertia middleware (`HandleInertiaRequests`) + `@inertiajs/vue3/server` listening on `http://127.0.0.1:13714` (`bootstrap/ssr/app.js`).
- Keep `resources/views/app.html` using `{{ vite(...) }}`, `{{ inertia_head }}`, and `{{ inertia }}`.
- Copy needed static brand assets (`public/images/`, `public/kasway-logo-*.svg`, favicons, `robots.txt`) from `kasway-v2`.

## Non-Goals

- Do NOT port dashboard (`/dashboard/**`), auth pages (`/sign-in`, `/create-account`, `/onboarding`, `/auth/callback`), or hosted checkout (`/pay/*`, `/l/*`).
- Do NOT pull Nuxt, Pinia, `@nuxt/content`, `better-sqlite3`, `three`, `ogl`, or heavy chart/table packages into `kasway`.

## Anti-Goals

- Breaking any existing API route (`/api/*`), `/up`, or `/api-reference` (Scalar).
- Client-only empty `<div id="app"></div>` initial responses (must render real HTML + `<title>`/`<meta>` via SSR).
- Hardcoding docs content in Rust handlers (serve directly from `content/en`, `content/id`, and `content/blog` Markdown files with frontmatter parsing).

## Architecture

1. **Rust side (`laravel-rust` 0.4.0)**:
   - `src/http/middleware/inertia.rs`: `HandleInertiaRequests` implementing `laravel::inertia::Middleware`.
   - `src/app.rs`: register `inertia::middleware(HandleInertiaRequests)` on `web` middleware group.
   - `src/services/content.rs`: lightweight Markdown + YAML frontmatter reader with section ordering, navigation tree builder, slug resolution, and safe HTML/TOC rendering (or pass parsed frontmatter + Markdown AST/HTML cleanly to Vue so SSR renders full semantic HTML immediately).
   - `src/http/handlers/site.rs`: thin handlers for marketing pages, blog index/show, docs (`en`/`id`), and `/docs` redirect.
   - `src/routes/web.rs`: wire all marketing, blog, docs, `/api-reference` (Scalar), and `/auth/google/*` routes.
2. **Frontend side (Vue 3 + TypeScript + Tailwind v4 + Vite)**:
   - `package.json` (root): `vue`, `@inertiajs/vue3`, `vite`, `@vitejs/plugin-vue`, `@tailwindcss/vite`, `tailwindcss`, `@tailwindcss/typography`, `lucide-vue-next`, `typescript`.
   - `vite.config.ts`: client build (`public/build/`) + SSR build (`bootstrap/ssr/app.js`).
   - `resources/views/app.html`: Inertia root template.
   - `resources/css/app.css`: Tailwind v4 + typography styles + Kasway theme tokens.
   - `resources/js/app.ts` & `resources/js/ssr.ts`: Inertia client hydration + SSR server (`@inertiajs/vue3/server`).
   - `resources/js/layouts/LandingLayout.vue` & `DocsLayout.vue`: navbar, footer, docs sidebar, locale switcher, TOC.
   - `resources/js/pages/`: marketing pages, `Products/*`, `Blog/Index.vue`, `Blog/Show.vue`, `Docs/Show.vue`.
   - `content/`: `en/`, `id/`, `blog/` copied cleanly from `kasway-v2`.
   - `public/`: brand SVGs, images, favicons, `robots.txt` copied cleanly from `kasway-v2`.

## Verification

- `npm run build` and `npm run build:ssr` succeed cleanly, generating `public/build/` and `bootstrap/ssr/app.js`.
- Feature tests (`tests/feature/site.rs`) verify Inertia responses for `/`, `/pricing`, `/products/checkout`, `/blog`, `/en/getting-started/introduction`, `/id/getting-started/introduction`, `/docs` redirect, and `/api-reference` (Scalar).
- Smoke-test live SSR server (`node bootstrap/ssr/app.js`) returns rendered HTML + `<title>` for initial page requests.

## Decisions

- Scope: all marketing pages + blog + docs EN & ID (skip dashboard/auth/checkout). (Decided by user.)
- Routing: Scalar moved to `/api-reference`; docs Markdown at `/en/*` & `/id/*`; `/docs` redirects to `/en/getting-started/introduction`. (Decided by user.)
- SSR: enabled via `laravel-rust` built-in Inertia SSR (`INERTIA_SSR=true`, port `13714`). (Decided by user.)
