# Kasway Multi-Language SDK Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add hybrid TypeScript, Rust, Go, and Flutter/Dart SDKs under `sdk/` covering all 100 paths / 131 operations from `resources/openapi.json` with idiomatic auth, error typing, and constant-time webhook HMAC-SHA256 verification.

**Architecture:** One lightweight Node generator (`sdk/scripts/generate.mjs`) reads `resources/openapi.json` and emits typed schemas and grouped endpoint methods for all 4 languages into `generated.*` files. Each SDK wraps those generated operations with a small hand-written core client handling base URL normalization (`https://api-sandbox.kasway.xyz/api` default), `Authorization: Bearer <token>` and `x-internal-api-token` headers, typed HTTP error decoding, and constant-time `X-Kasway-Signature` HMAC-SHA256 verification with optional replay tolerance.

**Tech Stack:**
- Generator: Node.js `v26.13.1` (zero npm deps, ESM `sdk/scripts/generate.mjs`)
- TypeScript SDK (`sdk/ts`): TypeScript + native `fetch` + `node:crypto` (with Web Crypto fallback) + `node:test`
- Rust SDK (`sdk/rust`): standalone `[workspace]` crate `kasway-sdk` (`reqwest`, `serde`, `serde_json`, `hmac`, `sha2`, `hex`, `subtle`, `thiserror`)
- Go SDK (`sdk/go`): Go `1.27.4` stdlib only (`net/http`, `encoding/json`, `crypto/hmac`, `crypto/sha256`, `crypto/subtle`, `encoding/hex`)
- Dart/Flutter SDK (`sdk/dart`): Dart `3.14.3` (`http`, `crypto`, `test`)

**Spec:** `docs/superpowers/specs/2026-12-20-multi-lang-sdk-design.md`

## Global Constraints

- Default base URL: `https://api-sandbox.kasway.xyz/api` (trailing slashes stripped; paths joined cleanly without double slashes or duplicate `/api`).
- Auth headers: `Authorization: Bearer <token>` (`bearerAuth`) and `x-internal-api-token: <token>` (`internalToken`).
- Webhook signature: `X-Kasway-Signature` equals `"sha256=" + lowercaseHex(HMAC-SHA256(secret, "{timestamp}.{body}"))`, verified in constant time against `X-Kasway-Timestamp` and raw request body string/bytes.
- Webhook replay tolerance: reject when `abs(now - parsedTimestamp) > maxAgeSeconds` (when `maxAgeSeconds > 0`), and reject non-numeric/empty timestamps.
- `sdk/rust` MUST be an isolated Cargo workspace (`[workspace]`) so root `Cargo.toml` and server build graph stay completely untouched.
- No private key custody, transaction signing, or covenant construction inside any SDK.
- All 100 paths / 131 operations and all 24 schemas from `resources/openapi.json` must be represented in every SDK.

## Review Focus

1. Trailing slash in `baseUrl` or leading slash in path producing `//` or missing `/` → normalize both in every SDK's request builder and test it.
2. Webhook signature header missing `sha256=` prefix, uppercase hex, wrong length, or malformed timestamp → fail closed (`false`) without panicking/throwing.
3. Non-JSON error bodies (e.g., `502 Bad Gateway` HTML from Caddy) → error wrapper still surfaces HTTP status code and raw body cleanly instead of crashing on JSON parse.
4. Path parameter values containing reserved characters (`/`, `?`, `#`, spaces) → URL-encode every substituted path segment in all 4 SDKs.
5. `query` parameters with `null`/`undefined`/empty values → omit unset query parameters instead of sending `key=null` or `key=undefined`.

---

### Task 1: OpenAPI Multi-Language Code Generator

**Files:**
- Create: `sdk/scripts/generate.mjs`
- Produces:
  - `sdk/ts/src/generated.ts`
  - `sdk/rust/src/generated.rs`
  - `sdk/go/generated.go`
  - `sdk/dart/lib/src/generated.dart`

**Interfaces:**
- Consumes: `resources/openapi.json` (OpenAPI 3.1.0, 100 paths, 131 operations, 24 schemas, 14 tags).
- Produces: deterministic generator executable via `node sdk/scripts/generate.mjs`, emitting typed schemas and tag-grouped API client methods delegating to each SDK's `request(method, path, options)` primitive.

- [ ] **Step 1: Write `sdk/scripts/generate.mjs`**
  - Read `resources/openapi.json`, resolve all 14 tags and 131 operations (`method`, `path`, `pathParams`, `queryParams`, `hasBody`, `security`, `operationId` or deterministic name derived from method + path).
  - Emit deterministic, formatted code for:
    - `sdk/ts/src/generated.ts` (24 exported types + tag namespaces calling `client.request<T>(...)`)
    - `sdk/rust/src/generated.rs` (24 serde structs/enums + tag accessors returning thin wrapper structs over `&KaswayClient`)
    - `sdk/go/generated.go` (24 structs/string-enum types + tag service fields calling `c.do(...)`)
    - `sdk/dart/lib/src/generated.dart` (24 typedefs/enums/classes + tag client classes calling `_client.request(...)`)
  - Ensure every path parameter is URL-encoded (`encodeURIComponent` / `urlencoding` or percent-encoder / `url.PathEscape` / `Uri.encodeComponent`).
- [ ] **Step 2: Run generator and verify counts**
  - Run: `node sdk/scripts/generate.mjs`
  - Expected: exit 0; prints `100 paths, 131 operations, 24 schemas` across all 4 targets.
- [ ] **Step 3: Commit**
  - `git add sdk/scripts/generate.mjs` (generated files committed with each SDK task).

---

### Task 2: TypeScript SDK (`sdk/ts`)

**Files:**
- Create: `sdk/ts/package.json`
- Create: `sdk/ts/tsconfig.json`
- Create: `sdk/ts/src/client.ts`
- Create: `sdk/ts/src/webhook.ts`
- Create: `sdk/ts/src/index.ts`
- Create: `sdk/ts/src/generated.ts` (from Task 1)
- Create: `sdk/ts/test/sdk.test.ts`
- Create: `sdk/ts/README.md`

**Interfaces:**
- Produces: `KaswayClient`, `KaswayError`, `verifyWebhookSignature({ secret, timestamp, body, signature, maxAgeSeconds?, nowSeconds? })`, plus all 14 tag namespaces (`auth`, `account`, `public`, `apiKeys`, `stores`, `invoices`, `paymentLinks`, `subscriptions`, `webhooks`, `checkout`, `explorer`, `arbitration`, `admin`, `internal`).

- [ ] **Step 1: Write unit tests in `sdk/ts/test/sdk.test.ts`** covering:
  - URL normalization (trailing slash on `baseUrl`, leading slash on path, query omitting `undefined`/`null`, path param encoding).
  - Auth headers (`Authorization: Bearer ...` and `x-internal-api-token`).
  - JSON API error decoding (`status`, `message`, `code`) and non-JSON error fallback (`502` HTML).
  - Webhook verification: valid signature, tampered body, wrong secret, missing `sha256=` prefix, wrong length, expired timestamp, malformed timestamp.
- [ ] **Step 2: Implement `sdk/ts/package.json`, `tsconfig.json`, `src/client.ts`, `src/webhook.ts`, `src/index.ts`, `README.md`.**
- [ ] **Step 3: Verify typecheck + tests**
  - Run: `node --test sdk/ts/test/sdk.test.ts` (via Node's native TypeScript stripping or `tsc` build).
  - Expected: all tests PASS, exit 0.
- [ ] **Step 4: Commit `sdk/ts`.**

---

### Task 3: Go SDK (`sdk/go`)

**Files:**
- Create: `sdk/go/go.mod`
- Create: `sdk/go/client.go`
- Create: `sdk/go/webhook.go`
- Create: `sdk/go/generated.go` (from Task 1)
- Create: `sdk/go/sdk_test.go`
- Create: `sdk/go/README.md`

**Interfaces:**
- Produces: `NewClient(opts ...Option) *Client`, `WithBaseURL`, `WithBearerToken`, `WithInternalToken`, `WithHTTPClient`, `*APIError`, `VerifyWebhookSignature(secret, timestamp, body, signature string, maxAgeSeconds int64, now ...int64) bool`, and tag services.

- [ ] **Step 1: Write tests in `sdk/go/sdk_test.go`** covering URL normalization, query omission, path param escaping, Bearer/internal headers, JSON & non-JSON `APIError`, and all webhook edge cases using `httptest.NewServer`.
- [ ] **Step 2: Implement `go.mod`, `client.go`, `webhook.go`, `README.md`.**
- [ ] **Step 3: Verify**
  - Run: `cd sdk/go && go test -v ./...`
  - Expected: PASS, exit 0.
- [ ] **Step 4: Commit `sdk/go`.**

---

### Task 4: Dart / Flutter SDK (`sdk/dart`)

**Files:**
- Create: `sdk/dart/pubspec.yaml`
- Create: `sdk/dart/lib/kasway_sdk.dart`
- Create: `sdk/dart/lib/src/client.dart`
- Create: `sdk/dart/lib/src/webhook.dart`
- Create: `sdk/dart/lib/src/generated.dart` (from Task 1)
- Create: `sdk/dart/test/sdk_test.dart`
- Create: `sdk/dart/README.md`

**Interfaces:**
- Produces: `KaswayClient`, `KaswayException`, `verifyWebhookSignature(...)`, and tag clients.

- [ ] **Step 1: Write tests in `sdk/dart/test/sdk_test.dart`** covering URL normalization, query omission, path param encoding, Bearer/internal headers, JSON & non-JSON `KaswayException`, and all webhook edge cases using `MockClient` from `package:http/testing.dart`.
- [ ] **Step 2: Implement `pubspec.yaml`, `lib/kasway_sdk.dart`, `lib/src/client.dart`, `lib/src/webhook.dart`, `README.md`.**
- [ ] **Step 3: Verify**
  - Run: `cd sdk/dart && dart pub get && dart analyze && dart test`
  - Expected: zero analyze issues, all tests PASS.
- [ ] **Step 4: Commit `sdk/dart`.**

---

### Task 5: Rust SDK (`sdk/rust`)

**Files:**
- Create: `sdk/rust/Cargo.toml` (with standalone `[workspace]` table)
- Create: `sdk/rust/src/lib.rs`
- Create: `sdk/rust/src/client.rs`
- Create: `sdk/rust/src/webhook.rs`
- Create: `sdk/rust/src/generated.rs` (from Task 1)
- Create: `sdk/rust/tests/sdk_tests.rs`
- Create: `sdk/rust/README.md`

**Interfaces:**
- Produces: `KaswayClient`, `KaswayError`, `verify_webhook_signature(secret, timestamp, body, signature, max_age_secs, now_secs) -> bool`, and tag accessors (`client.invoices()`, `client.checkout()`, etc.).

- [ ] **Step 1: Write tests in `sdk/rust/tests/sdk_tests.rs`** covering URL normalization, query omission, path param encoding, Bearer/internal headers, JSON & non-JSON error decoding, and all webhook edge cases.
- [ ] **Step 2: Implement `Cargo.toml`, `src/lib.rs`, `src/client.rs`, `src/webhook.rs`, `README.md`.**
- [ ] **Step 3: Verify**
  - Run: `cargo test --manifest-path sdk/rust/Cargo.toml`
  - Expected: PASS, exit 0.
- [ ] **Step 4: Commit `sdk/rust`.**

---

### Task 6: Cross-SDK Verification & Final Summary

- [ ] Verify `node sdk/scripts/generate.mjs` produces clean, reproducible output with zero diff.
- [ ] Confirm `sdk/ts`, `sdk/go`, `sdk/dart`, `sdk/rust` tests all pass and root `Cargo.toml` is untouched.
- [ ] Confirm `git status` is clean on `feat/multi-lang-sdk` (no push/PR/merge unless asked).
