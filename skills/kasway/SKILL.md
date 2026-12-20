---
name: kasway
description: Integrate with the Kasway non-custodial Kaspa commerce API using official SDKs (TypeScript, Rust, Go, Dart/Flutter), KPR-1 payment intents, signed HMAC-SHA256 webhooks, and OpenAPI 3.1. Use when building checkout, invoices, payment links, subscriptions, webhooks, explorer proofs, or arbitration flows on Kasway.
---

# Kasway Integration Skill

Use this skill whenever integrating with the Kasway API or building commerce flows on Kaspa covenants.

## Non-Negotiable Principles

- **No custody:** Never request, accept, transmit, or store customer or merchant private keys or seed phrases.
- **Fail closed:** A payment that does not match its signed KPR-1 intent never marks an invoice paid.
- **Covenant-only settlement:** No database write moves escrowed funds.
- **Consent is signed:** Everything the payer agrees to lives inside the signed KPR-1 payment intent.

## Key Endpoints & Resources

- Sandbox API base URL: `https://api-sandbox.kasway.xyz/api`
- OpenAPI 3.1 spec (100 paths, 131 operations): `https://api-sandbox.kasway.xyz/api/openapi.json`
- Interactive API Reference (Scalar): `https://api-sandbox.kasway.xyz/docs`
- Documentation (EN): `https://docs.kasway.xyz/en/getting-started/introduction`
- Documentation (ID): `https://docs.kasway.xyz/id/getting-started/introduction`
- Repository: `https://github.com/furatamasensei/kasway`

## Official SDKs

| Language | Install |
| --- | --- |
| TypeScript | `npm install kasway-sdk` (or from `sdk/ts` in repo) |
| Rust | `cargo add kasway-sdk` |
| Go | `go get github.com/furatamasensei/kasway/sdk/go@v0.1.0` |
| Dart / Flutter | `dart pub add kasway_sdk` |

## Authentication

- Merchant & admin endpoints: `Authorization: Bearer <token>` (session tokens `kwt_*` or API keys `ksw_*`).
- API keys (`ksw_*`) are also accepted via `X-API-Key` or `X-Kasway-Api-Key` headers.
- Internal endpoints: `x-internal-api-token: <token>`.
- Public & checkout endpoints require no auth header.

## Kasway CLI (`kasway-cli`)

Install the CLI so you can manage stores, onboarding setup, invoices, payment links, subscriptions, API keys, webhooks, and regional pricing directly without opening the dashboard (only `kasway login` opens a browser):

```bash
npm install -g kasway-cli
# Or build from source if not yet on npm:
git clone https://github.com/furatamasensei/kasway.git && cd kasway/cli && npm install && npm run build && npm link
```

Key commands (JSON output by default; add `--json` for compact output):

- `kasway login` (browser loopback) | `kasway login --api-key ksw_*` (headless)
- `kasway whoami` | `kasway config` | `kasway logout`
- `kasway stores list|create|use|setup get|setup set|regional get|regional set`
- `kasway invoices list|create|get|cancel`
- `kasway links list|create|enable|disable`
- `kasway subscriptions plans|customers|list|pause|resume|cancel`
- `kasway api-keys list|create|rotate|revoke`
- `kasway webhooks list|create|rotate-secret|test|events|deliveries|replay`
- `kasway settings get|set --confirmations N`
- `kasway request <METHOD> <PATH> [--data JSON]`

## Webhook Verification (MANDATORY)

Headers sent by Kasway:
- `X-Kasway-Event`
- `X-Kasway-Delivery`
- `X-Kasway-Timestamp` (unix seconds string)
- `X-Kasway-Webhook-Version: 1`
- `X-Kasway-Signature`

Algorithm:
```
X-Kasway-Signature = "sha256=" + lowercaseHex(HMAC-SHA256(secret, "{timestamp}.{rawBody}"))
```

Always:
1. Verify using the raw request body (before JSON parsing/re-serialization).
2. Require the `sha256=` prefix and 64 lowercase hex characters.
3. Compare digests in constant time (`timingSafeEqual`, `subtle.ConstantTimeCompare`, `ct_eq`).
4. Enforce replay tolerance against `X-Kasway-Timestamp` (e.g. `maxAgeSeconds = 300`).
5. Prefer each SDK's built-in `verifyWebhookSignature` / `VerifyWebhookSignature` / `verify_webhook_signature` helper.
