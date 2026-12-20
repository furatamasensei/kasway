# Kasway Multi-Language SDK Design

Date: 2026-12-20
Status: Draft (awaiting approval)

## Intent & Why

Provide official, ergonomic SDKs in **TypeScript**, **Rust**, **Go**, and **Flutter/Dart** so merchant and wallet integrators can call the Kasway API (`https://api-sandbox.kasway.xyz/api`, or any self-hosted base URL) without hand-rolling HTTP calls, auth headers, error parsing, or webhook signature verification.

## Goals

- Live in this monorepo under:
  - `sdk/ts` (`@kasway/sdk`, TypeScript, zero runtime HTTP deps using standard `fetch`)
  - `sdk/rust` (`kasway-sdk`, standalone crate or workspace member; async `reqwest` + `serde`)
  - `sdk/go` (`github.com/furatamasensei/kasway/sdk/go`, standard library `net/http` + `crypto/hmac`)
  - `sdk/dart` (`kasway_sdk`, pure Dart compatible with Flutter using `http` + `crypto`)
- Cover **all 100 paths / 131 operations** from `resources/openapi.json` (OpenAPI 3.1.0), grouped cleanly by API tag (`auth`, `account`, `public`, `apiKeys`, `stores`, `invoices`, `paymentLinks`, `subscriptions`, `webhooks`, `checkout`, `explorer`, `arbitration`, `admin`, `internal`).
- Include idiomatic core ergonomics in every language:
  - Base URL configuration (defaulting to `https://api-sandbox.kasway.xyz/api`) + optional `bearerToken` / `internalToken`.
  - Typed HTTP error wrapper exposing status code, error message, optional error `code`, and raw body.
  - Constant-time webhook signature verification matching `src/jobs/deliver_webhook.rs`:
    `X-Kasway-Signature = "sha256=" + hex(HMAC-SHA256(secret, "{timestamp}.{body}"))` (with optional max-age replay tolerance check against `X-Kasway-Timestamp`).
  - Re-generable OpenAPI types / method manifests driven from `resources/openapi.json` (a single small Node generator script `sdk/scripts/generate.mjs` keeping types/operations in sync with the spec).
- Unit tests in each SDK covering request construction, auth headers, error decoding, and webhook signature verification (valid, tampered body, wrong secret, expired timestamp).

## Non-Goals

- No private key custody, transaction signing, or covenant script building in the SDKs (that stays in wallets / `crates/kasway-covenant`).
- No publishing to npm / crates.io / pub.dev / Go module proxy in this task.
- No Flutter UI widgets (pure Dart HTTP/model SDK usable by both Flutter and CLI/server Dart apps).

## Anti-Goals

- Failing open on webhook verification (must use constant-time comparison and reject malformed headers or missing `sha256=` prefix).
- Adding heavy third-party frameworks where standard library primitives work cleanly.
- Duplicating diverging endpoint lists by hand without a single source of truth (`resources/openapi.json`).

## Constraints

- Source of truth: `resources/openapi.json` (OpenAPI 3.1.0, 100 paths, 24 schemas, 14 tags).
- Security schemes: `bearerAuth` (`Authorization: Bearer <token>`) and `internalToken`.
- Server default in spec is `/api`, so clients always normalize trailing slashes and prepend `/api` base URL properly.
- Local toolchains verified: Node `v26.13.1` / npm `11.20.0`, Go `1.27.4`, Dart `3.14.3`, Cargo `1.100.0`.
- Keep `sdk/rust` isolated from the root app binary build (do not add heavy SDK deps like `reqwest` to root `Cargo.toml`; keep `sdk/rust/Cargo.toml` independent with `[workspace]` table so root builds stay unaffected).

## Approaches Considered

1. **Full OpenAPI-generated clients only**: fast and automatically synced, but produces verbose, un-idiomatic APIs and omits Kasway webhook HMAC verification and clean auth/error ergonomics.
2. **Hand-written core flows only**: clean API for invoices/checkout/webhooks, but leaves out arbitration, explorer, admin, subscriptions, and payment links, and drifts from `resources/openapi.json`.
3. **Hybrid (selected)**: thin, idiomatic hand-written client core per language (HTTP transport, auth headers, typed errors, webhook HMAC verification) paired with a lightweight generator script reading `resources/openapi.json` to emit typed models and all 131 endpoint methods grouped by tag.

## Decisions

- Location: monorepo (`sdk/ts`, `sdk/rust`, `sdk/go`, `sdk/dart`) + `sdk/scripts/generate.mjs`.
- Architecture: hybrid (selected by user).
- Each SDK includes a minimal `README.md` with quickstart + webhook verification example.

## Left to the Builder

- Exact helper method naming conventions idiomatic to each language (camelCase in TS/Dart, snake_case in Rust, PascalCase in Go).
- Whether `sdk/ts` tests use Node's built-in `node:test` runner (zero extra test deps).
- Exact mapping of OpenAPI `object`/`anyOf`/untyped responses to language-native dynamic JSON types (`unknown`/`Record<string, unknown>`, `serde_json::Value`, `any`/`map[string]any`, `Map<String, dynamic>`).
