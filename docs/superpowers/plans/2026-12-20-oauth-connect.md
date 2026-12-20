# OAuth 2.0 "Connect with Kasway" Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a multi-partner OAuth 2.0 Authorization Code + PKCE (`S256`) flow so SaaS POS merchants can connect a Kasway store without Turnstile or copy-pasting credentials, receiving a store-scoped `kwt_...` token, `store_id`, and optional one-time `webhook_secret`.

**Architecture:** Self-service `oauth_clients` and short-lived single-use `oauth_authorization_codes` live in Postgres/SQLite alongside an extended `access_tokens` table (nullable `store_id`, `oauth_client_id`, `scopes`). `ApiTokens` exposes the resolved token scope in request extensions so `ensure_owns_store` and non-store routes enforce fail-closed isolation. A Vue/Inertia page at `GET /oauth/authorize` renders the consent screen and redirects back via `POST /api/oauth/authorize`; `POST /api/oauth/token` exchanges the code with PKCE `S256` without Turnstile.

**Tech Stack:** Rust (`laravel-rust`), SQL migrations, SHA-256 (`crate::support::canonical`), Base64URL (existing crate or std helper), Vue 3 + Inertia + Tailwind (`resources/js/pages/Auth/OAuthAuthorize.vue`).

**Spec:** `docs/superpowers/specs/2026-12-20-oauth-connect-design.md`

## Global Constraints

- No custody: never receive or store merchant or customer private keys.
- Fail closed: reject `plain` PKCE, wildcard/mismatched `redirect_uri`, expired or reused codes, revoked clients, and cross-store access.
- Secrets (`code`, `kwt_...`) stored only as SHA-256 hashes; `webhook_secret` encrypted via `Encrypted<String>` and returned once on token exchange.
- Existing user-scoped `kwt_...` tokens (`store_id = NULL`) continue to work unchanged.
- Single-use auth code TTL is 5 minutes; `used_at` marked atomically inside a DB transaction.
- `webhook_url` requires `https://` (except `http://localhost` and `http://127.0.0.1` for local dev).

## Review Focus

- **Reused or concurrent token exchange** — two `POST /api/oauth/token` requests with the same `code` must let at most one succeed; the other returns `400`/`401` and creates no duplicate token or webhook endpoint.
- **Store-scoped token hitting non-store routes** — calling `/api/api-keys`, `/api/oauth-clients`, `POST /api/stores`, `/api/confirmation-policy`, `/api/default-store`, or `/api/admin/*` with a store-scoped `kwt_...` token must return `403`.
- **Store-scoped token hitting another store owned by the same user** — `GET /api/stores/{other_store}/invoices` with a token scoped to `store_a` must return `404` even though the user owns both stores.
- **Revoked client during authorize or exchange** — a client revoked after issuing a code must be rejected at `POST /api/oauth/token` as well as `POST /api/oauth/authorize`.
- **Cancel redirect open-redirect attempt** — `GET /oauth/authorize` must validate `client_id` + exact `redirect_uri` before offering or executing any Cancel redirect back to `redirect_uri?error=access_denied`.

---

## File Structure

- Create: `database/migrations/2026_12_20_000010_create_oauth_tables.rs` — creates `oauth_clients`, `oauth_authorization_codes`, and alters `access_tokens`.
- Create: `src/models/oauth.rs` — `OAuthClient`, `OAuthAuthorizationCode`, `OAuthClientPolicy`.
- Modify: `src/models/access.rs` — add nullable `store_id`, `oauth_client_id`, `scopes` to `AccessToken`.
- Modify: `src/models/mod.rs` — export `oauth` types.
- Modify: `src/http/guards.rs` — store resolved `TokenScope` in request extensions; add `issue_store_token`.
- Modify: `src/http/middleware.rs` — enforce `TokenScope` in `ensure_owns_store`; add `ensure_user_token` middleware.
- Create: `src/http/handlers/oauth_clients.rs` — CRUD (`index`, `store`, `show`, `update`, `destroy`) for self-service OAuth clients.
- Create: `src/http/handlers/oauth.rs` — `authorize` (`POST /api/oauth/authorize`), `token` (`POST /api/oauth/token`), `client_info` helper.
- Modify: `src/http/handlers/mod.rs` — export `oauth` and `oauth_clients`.
- Modify: `src/http/handlers/stores.rs` — filter `GET /api/stores` to the bound store when authenticated with a store-scoped token.
- Modify: `src/routes/api.rs` — register public `POST /oauth/token`, merchant `POST /oauth/authorize`, `oauth-clients` resource, and apply `ensure_user_token` to non-store management routes.
- Modify: `src/http/handlers/site.rs` — add `oauth_authorize` handler rendering `Auth/OAuthAuthorize`.
- Modify: `src/routes/web.rs` — add `GET /oauth/authorize`.
- Create: `resources/js/pages/Auth/OAuthAuthorize.vue` — consent screen matching `SignIn.vue`.
- Create: `tests/feature/oauth.rs` and register in `tests/feature/main.rs` — feature tests covering all flows and Review Focus cases.

---

### Task 1: Schema, Models, and Token Scope Infrastructure

**Files:**
- Create: `database/migrations/2026_12_20_000010_create_oauth_tables.rs`
- Create: `src/models/oauth.rs`
- Modify: `src/models/access.rs`
- Modify: `src/models/mod.rs`
- Modify: `src/http/guards.rs`
- Modify: `src/http/middleware.rs`

**Interfaces:**
- Produces:
  - `OAuthClient`, `OAuthAuthorizationCode`, `OAuthClientPolicy` in `crate::models`
  - `AccessToken` fields: `store_id: Option<u64>`, `oauth_client_id: Option<u64>`, `scopes: Option<Json<Vec<ApiScope>>>`
  - `pub struct TokenScope { pub store_id: Option<u64>, pub scopes: Option<Vec<ApiScope>> }` in `crate::http::guards`
  - `pub async fn issue_store_token(user: &User, store: &Store, client: &OAuthClient, scopes: Vec<ApiScope>) -> laravel::Result<String>`
  - `ensure_user_token` middleware in `crate::http::middleware`

- [ ] **Step 1: Create migration `database/migrations/2026_12_20_000010_create_oauth_tables.rs`**
  - Create `oauth_clients` (`id`, `user_id` FK cascade, `client_id` unique string, `name` string, `redirect_uris` json, `revoked_at` nullable timestamp, `timestamps`).
  - Create `oauth_authorization_codes` (`id`, `oauth_client_id` FK cascade, `user_id` FK cascade, `store_id` FK cascade, `code_hash` unique string, `redirect_uri` text, `code_challenge` string, `code_challenge_method` string, `scopes` json, `webhook_url` nullable text, `expires_at` timestamp, `used_at` nullable timestamp, `timestamps`).
  - Alter `access_tokens`: add nullable `store_id` FK `stores.id` (null on delete or cascade), nullable `oauth_client_id` FK `oauth_clients.id` (set null), nullable `scopes` json.
- [ ] **Step 2: Create `src/models/oauth.rs` and update `src/models/access.rs` & `src/models/mod.rs`**
  - Define `OAuthClient` (`#[model(route_key = "client_id")]` or `id` — use `client_id` so URLs are `/api/oauth-clients/kwo_...`), `OAuthAuthorizationCode`, `OAuthClientPolicy::manage` (deny as not found if `user.id != client.user_id`).
  - Add nullable `store_id`, `oauth_client_id`, `scopes` fields to `AccessToken`.
- [ ] **Step 3: Update `src/http/guards.rs` and `src/http/middleware.rs`**
  - In `ApiTokens::user`, insert `TokenScope { store_id: token.store_id, scopes: ... }` into `request.extensions_mut()` when authenticated via `AccessToken`.
  - Add `issue_store_token`.
  - In `ensure_owns_store`, if `TokenScope.store_id` is `Some(bound)` and `bound != store.id`, return `404`.
  - Add `ensure_user_token` middleware that returns `403` if `TokenScope.store_id` is `Some(_)`.
- [ ] **Step 4: Commit**

---

### Task 2: OAuth Client Self-Service API & Route Wiring

**Files:**
- Create: `src/http/handlers/oauth_clients.rs`
- Modify: `src/http/handlers/mod.rs`
- Modify: `src/http/handlers/stores.rs`
- Modify: `src/routes/api.rs`

**Interfaces:**
- Consumes: `OAuthClient`, `OAuthClientPolicy`, `TokenScope`, `ensure_user_token`
- Produces:
  - `GET /api/oauth-clients`, `POST /api/oauth-clients`, `GET /api/oauth-clients/{oauth_client}`, `PUT /api/oauth-clients/{oauth_client}`, `DELETE /api/oauth-clients/{oauth_client}`
  - Validates each `redirect_uri` is absolute `https://` (or `http://localhost` / `http://127.0.0.1`), no fragment, no wildcard.

- [ ] **Step 1: Implement `src/http/handlers/oauth_clients.rs`**
  - `index`: lists authenticated user's clients.
  - `store`: validates `name` & non-empty `redirect_uris`, generates `kwo_` + 24 random chars, persists and returns `Created`.
  - `show`, `update`, `destroy`: authorize via `OAuthClientPolicy::manage`; `destroy` sets `revoked_at = now()`.
- [ ] **Step 2: Filter `stores::index` in `src/http/handlers/stores.rs`**
  - If `request.extensions().get::<TokenScope>()` has `store_id: Some(bound)`, filter query by `Store::id.eq(bound)`.
- [ ] **Step 3: Wire `ensure_user_token` in `src/routes/api.rs`**
  - Wrap `api_keys`, `api_keys::rotation`, `oauth_clients`, `stores::store`, `confirmation_policy`, `default_store`, and `/admin` with `ensure_user_token`.
- [ ] **Step 4: Commit**

---

### Task 3: OAuth Authorize & Token Exchange API

**Files:**
- Create: `src/http/handlers/oauth.rs`
- Modify: `src/http/handlers/mod.rs`
- Modify: `src/routes/api.rs`

**Interfaces:**
- Consumes: `OAuthClient`, `OAuthAuthorizationCode`, `Store`, `WebhookEndpoint`, `WebhookEventType`, `guards::issue_store_token`, `canonical::sha256`
- Produces:
  - `POST /api/oauth/authorize` (authenticated user token via `ensure_user_token`)
  - `POST /api/oauth/token` (public, throttled, no Turnstile)
  - `GET /api/oauth/clients/{client_id}` (public metadata helper for consent screen? Or pass props from Inertia handler `site::oauth_authorize` so no extra API call is needed — pass props from `site::oauth_authorize`!)

- [ ] **Step 1: Implement `POST /api/oauth/authorize` in `src/http/handlers/oauth.rs`**
  - Validate `client_id` exists and `revoked_at.is_none()`.
  - Validate `redirect_uri` matches one element of `client.redirect_uris` verbatim.
  - Validate `code_challenge_method == "S256"` and `code_challenge` length 43..=128.
  - Validate `store_id` (`public_id`) belongs to authenticated user (`StorePolicy::manage`).
  - Validate optional `webhook_url` (`https://` or `http://localhost` / `http://127.0.0.1`).
  - Validate requested `scopes` (default to invoice read/write if omitted or require explicit valid `ApiScope` values).
  - Create `OAuthAuthorizationCode` with `code = "kwc_" + random(48)`, stored as `canonical::sha256(&code)`, `expires_at = now + 5m`.
  - Return `{ "redirect_url": "<redirect_uri>?code=...&state=..." }` (preserving existing query params cleanly via `url::Url` or query builder).
- [ ] **Step 2: Implement `POST /api/oauth/token` in `src/http/handlers/oauth.rs`**
  - Validate `grant_type == "authorization_code"`.
  - Inside `db::transaction`:
    - Load `OAuthAuthorizationCode` by `canonical::sha256(&code)` with `client` and `store`.
    - Reject if missing, `used_at.is_some()`, `expires_at.is_past()`, `client.revoked_at.is_some()`, `client.client_id != input.client_id`, or `code.redirect_uri != input.redirect_uri`.
    - Verify PKCE: `BASE64URL_NO_PAD(SHA256(code_verifier.as_bytes())) == code.code_challenge` (constant-time hash compare).
    - Atomically mark `used_at = now` with conditional update (`WHERE used_at IS NULL`) and abort if 0 rows updated (prevents concurrent reuse).
    - Issue store-scoped `kwt_...` via `guards::issue_store_token`.
    - If `code.webhook_url` is `Some(url)`, generate `whsec_` + 48 random chars, create `WebhookEndpoint` for the store with default invoice/payment events and encrypted secret, include `"webhook_secret"` in response.
  - Return JSON: `access_token`, `token_type: "bearer"`, `store_id` (`store.public_id`), `scope` (space-separated), and optional `webhook_secret`.
- [ ] **Step 3: Wire routes in `src/routes/api.rs`**
  - Add `route.post("/oauth/token", oauth::token)` in `public`.
  - Add `route.post("/oauth/authorize", oauth::authorize)` in `merchant` under `ensure_user_token`.
- [ ] **Step 4: Commit**

---

### Task 4: Consent Page (`GET /oauth/authorize`)

**Files:**
- Modify: `src/http/handlers/site.rs`
- Modify: `src/routes/web.rs`
- Create: `resources/js/pages/Auth/OAuthAuthorize.vue`

**Interfaces:**
- Consumes: `POST /api/oauth/authorize`, `useKaswayApi()` composable, `OAuthClient` validated server-side
- Produces: Inertia page `Auth/OAuthAuthorize` with props `client: Option<{ client_id, name, redirect_uri }>`, `error: Option<String>`, `params: { client_id, redirect_uri, code_challenge, code_challenge_method, scope, state, webhook_url }`.

- [ ] **Step 1: Add `oauth_authorize` handler in `src/http/handlers/site.rs` and route in `src/routes/web.rs`**
  - Validate `client_id` (exists & not revoked), exact `redirect_uri` match, and `code_challenge_method == "S256"` server-side before rendering `client` / allowing Cancel redirect.
  - Pass validation error prop if invalid (never allow redirecting to an unvalidated `redirect_uri`).
- [ ] **Step 2: Create `resources/js/pages/Auth/OAuthAuthorize.vue`**
  - Reuse `LandingLayout` + `SignIn.vue` card layout.
  - If unauthenticated, show inline link/redirect to `/sign-in` preserving return URL (or prompt sign-in).
  - If authenticated, display partner name, exact `redirect_uri` host, requested scopes, optional `webhook_url`, and store dropdown from `useKaswayApi()` stores.
  - Approve calls `POST /api/oauth/authorize` and navigates to `res.redirect_url`.
  - Cancel navigates to validated `redirect_uri?error=access_denied&state=...`.
- [ ] **Step 3: Commit**

---

### Task 5: Feature Tests & Verification

**Files:**
- Create: `tests/feature/oauth.rs`
- Modify: `tests/feature/main.rs`

- [ ] **Step 1: Write feature tests in `tests/feature/oauth.rs`**
  - `oauth_clients_crud_is_owner_scoped`
  - `oauth_connect_pkce_happy_path_with_optional_webhook` (asserts `kwt_...`, `store_id`, `scope`, `webhook_secret` returned once, `WebhookEndpoint` created)
  - `oauth_connect_rejects_pkce_mismatch_plain_and_reused_or_expired_code`
  - `oauth_connect_rejects_redirect_uri_mismatch_and_revoked_client`
  - `store_scoped_token_is_isolated_to_its_store_and_blocked_from_management_routes` (tests cross-store `404` on same user, `GET /api/stores` filtered, and `403` on `/api/api-keys`, `/api/oauth-clients`, `POST /api/stores`, `/api/admin/overview`)
  - `oauth_authorize_web_page_validates_client_and_redirect_uri`
- [ ] **Step 2: Run verification gate once**
  - `cargo check`
  - `cargo test --test feature oauth`
  - Verify `git diff --check`
- [ ] **Step 3: Commit**
