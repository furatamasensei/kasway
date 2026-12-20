# Design: OAuth 2.0 "Connect with Kasway" (Auth Code + PKCE)

Date: 2026-12-20
Status: Draft (awaiting approval)

## Intent & Why

Multi-tenant SaaS POS partners need each merchant to connect their own Kasway store so payments go straight to the merchant's own Kaspa wallet. Today `POST /api/register` and `POST /api/login` require Cloudflare Turnstile, forcing merchants to manually copy-paste their Store ID and API key/token into the POS.

This design adds a standard OAuth 2.0 Authorization Code + PKCE (`S256`) flow so merchants can click **Connect with Kasway**, sign in, pick a store, approve requested scopes, and redirect back to the POS with a store-scoped `kwt_...` token, `store_id` (`public_id`), and an optional one-time `webhook_secret`.

## Goals, Non-Goals, Anti-Goals

**Goals**
- Multi-partner OAuth client registration stored in the database (`oauth_clients`), self-service for authenticated merchants.
- Public OAuth 2.0 Authorization Code + PKCE (`S256`) flow without Turnstile on `POST /api/oauth/token`.
- Store-scoped `kwt_...` `AccessToken` enforced across `/stores/{store}/...` routes.
- Optional `webhook_url` consent that auto-creates a `WebhookEndpoint` on token exchange and returns `webhook_secret` once.
- Full-stack consent UI at `GET /oauth/authorize` (Vue/Inertia, matching `/sign-in` style).

**Non-Goals**
- Client secrets / confidential-client-only flow (POS apps use public PKCE `S256`).
- Refresh tokens or dynamic client registration (RFC 7591).
- Changing Kaspa covenant scripts or settlement flow.

**Anti-Goals**
- Never store or receive merchant/customer private keys (no custody).
- Never accept wildcard `redirect_uri` or `plain` PKCE (fail closed against open redirects and downgrade attacks).
- Never allow a store-scoped token to read or mutate another store, manage `api_keys`, manage `oauth_clients`, or access `/admin`.

## Approaches Considered

1. **OAuth client storage**
   - *Static config*: rejected — prevents multiple SaaS POS partners from registering without redeploys.
   - **Database self-service `oauth_clients` (picked)**: any authenticated merchant can register/manage partner apps via API/dashboard.
2. **Store-scoped token storage**
   - *Separate `oauth_tokens` table*: rejected — duplicates `ApiTokens` guard logic, expiry, and `last_used_at` tracking.
   - **Extend `AccessToken` with nullable `store_id`, `scopes`, `oauth_client_id` (picked)**: keeps one `kwt_...` token model and single `ApiTokens` guard; existing user-scoped tokens stay valid with `store_id = NULL`.
3. **Optional webhook secret**
   - *Select existing endpoint / post-connect API call*: rejected — adds manual setup steps for POS partners.
   - **Optional `webhook_url` at authorize -> auto-create on token exchange (picked)**: avoids orphaned endpoints for abandoned codes and delivers `webhook_secret` once alongside the token.

## Data Model

### New table: `oauth_clients`
- `id`: PK
- `user_id`: FK `users.id` (owner merchant)
- `client_id`: unique string (`kwo_` prefix)
- `name`: string
- `redirect_uris`: JSON array of exact allowed redirect URLs
- `revoked_at`: nullable timestamp
- `created_at`, `updated_at`

### New table: `oauth_authorization_codes`
- `id`: PK
- `oauth_client_id`: FK `oauth_clients.id`
- `user_id`: FK `users.id`
- `store_id`: FK `stores.id`
- `code_hash`: unique SHA-256 hex string
- `redirect_uri`: string (exact value used during authorize)
- `code_challenge`: string (base64url SHA-256 of verifier)
- `code_challenge_method`: string (must be `S256`)
- `scopes`: JSON `Vec<ApiScope>`
- `webhook_url`: nullable string
- `expires_at`: timestamp (5 minutes from issuance)
- `used_at`: nullable timestamp
- `created_at`, `updated_at`

### Alter table: `access_tokens`
- `store_id`: nullable FK `stores.id`
- `oauth_client_id`: nullable FK `oauth_clients.id`
- `scopes`: nullable JSON `Vec<ApiScope>`

## Routes & API Contract

### Authenticated merchant routes (`src/routes/api.rs`)
- `GET /api/oauth-clients` — list current user's clients
- `POST /api/oauth-clients` — create client (`name`, `redirect_uris`), returns generated `client_id`
- `GET /api/oauth-clients/{oauth_client}` — show owned client
- `PUT /api/oauth-clients/{oauth_client}` — update `name` / `redirect_uris`
- `DELETE /api/oauth-clients/{oauth_client}` — revoke client (`revoked_at`)
- `POST /api/oauth/authorize` — approve consent (`client_id`, `redirect_uri`, `code_challenge`, `code_challenge_method`, `store_id`, `scopes`, optional `state`, optional `webhook_url`). Validates ownership, exact `redirect_uri`, `S256`, valid scopes, and non-revoked client; stores hashed code; returns `{ "redirect_url": "..." }`.

### Public API route (`src/routes/api.rs`, throttled, no Turnstile)
- `POST /api/oauth/token` — exchange authorization code:
  - Request: `grant_type=authorization_code`, `code`, `client_id`, `redirect_uri`, `code_verifier`
  - Verifies atomically that code exists, is unused, not expired, matches `client_id` and exact `redirect_uri`, client is not revoked, and `BASE64URL(SHA256(code_verifier)) == code_challenge`.
  - Marks `used_at` in transaction.
  - Issues store-scoped `AccessToken` (`kwt_...`) with `store_id`, `oauth_client_id`, `scopes`.
  - If `webhook_url` is present, creates `WebhookEndpoint` for that store with default invoice/payment events and encrypted generated secret.
  - Response:
    ```json
    {
      "access_token": "kwt_...",
      "token_type": "bearer",
      "store_id": "store_...",
      "scope": "commerce:invoices:read commerce:invoices:write",
      "webhook_secret": "whsec_..."
    }
    ```
    (`webhook_secret` omitted when no `webhook_url` was consented.)

### Web route (`src/routes/web.rs`)
- `GET /oauth/authorize` — Inertia page `resources/js/pages/Auth/OAuthAuthorize.vue`:
  - If not signed in, displays sign-in prompt / redirects to `/sign-in` preserving the `/oauth/authorize?...` query string.
  - Shows partner client name, exact `redirect_uri` host, requested scopes, optional `webhook_url`, and store selector for the merchant's stores.
  - On Approve, calls `POST /api/oauth/authorize` and redirects browser to returned `redirect_url`.
  - On Cancel, redirects to `redirect_uri?error=access_denied&state=...` (only after validating `client_id` + exact `redirect_uri`).

## Token Scoping Enforcement

- `ApiTokens` guard attaches/exposes the resolved `AccessToken` context (or `store_id` + `scopes`) to the request extensions when authenticating with `kwt_...`.
- `ensure_owns_store` verifies:
  1. `auth.authorize(StorePolicy::manage, &store)` (existing owner check).
  2. If authenticated via a store-scoped token, `token.store_id == Some(store.id)`; otherwise deny as `404`.
- Store-scoped tokens are rejected (`403`) on non-store-scoped management routes (`api_keys`, `oauth_clients`, `stores::store`, `confirmation_policy`, `default_store`, `/admin`).
- `GET /api/stores` returns only the bound store when called with a store-scoped token.

## Security Details

- `code` and `kwt_...` are cryptographically random and stored only as SHA-256 hashes.
- `code` TTL is 5 minutes; single-use enforced in DB transaction.
- `redirect_uri` must match an entry in `oauth_clients.redirect_uris` verbatim (no prefix/wildcard matching).
- `code_challenge_method` accepts only `S256`.
- `webhook_url` requires `https://` (allowing `http://localhost` / `http://127.0.0.1` for local dev).

## Left to the Builder

- Exact UI layout polish of `OAuthAuthorize.vue` matching existing `SignIn.vue` Tailwind/glass styling.
- Exact default `WebhookEventType` list for auto-created endpoints (e.g., `invoice.created`, `invoice.paid`, `invoice.expired`, `invoice.cancelled`, `payment.confirmed`, `invoice.refunded`).
- Feature tests using the existing Laravel for Rust test harness covering happy path, PKCE mismatch, expired/reused code, `redirect_uri` mismatch, cross-store denial, and optional webhook creation.
