# Kasway Merchant Dashboard Design

Date: 2026-12-20
Status: Approved by user

## Goals

- Add full merchant setup dashboard inside this Inertia + Vue 3 repo under `/dashboard/**`, plus `/sign-in` and `/register`.
- Authenticate via existing REST API tokens (`/api/login`, `/api/register`, `/api/logout`) stored client-side as `Bearer kwt_*`.
- Cover all merchant setup surfaces backed by existing `src/routes/api.rs` endpoints:
  - `/dashboard` (overview metrics & recent invoices)
  - `/dashboard/stores` (list/create/default store)
  - `/dashboard/stores/setup` (payout, tax, split, redirect, webhook setup)
  - `/dashboard/invoices` (list/create/cancel)
  - `/dashboard/payment-links` (list/create/toggle)
  - `/dashboard/api-keys` (list/create/rotate/revoke — secret shown once)
  - `/dashboard/webhooks` (endpoints CRUD, rotate secret, test event, events & deliveries replay)
  - `/dashboard/subscriptions` (plans, customers, subscriptions CRUD + re-bill)
  - `/dashboard/regional-pricing` (view/update)
  - `/dashboard/settings` (account profile & confirmation policy)
- Link marketing navbar/footer CTAs (`Get Access`, `Get started`) cleanly to `/dashboard` or `/sign-in` where appropriate.

## Constraints

- No custody: dashboard never asks for or stores private keys or seed phrases.
- SSR-safe: all `localStorage` access guarded with `typeof window !== "undefined"` / `onMounted`.
- Zero new npm dependencies required (uses Vue 3 + `lucide-vue-next` + existing Tailwind v4 tokens).
