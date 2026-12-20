---
title: "KPR-1 Explorer APIs"
description: "Public, read-only KPR-1 payment fact lookups for explorers and wallet verification."
canonical_url: "https://docs.kasway.xyz/en/payments/kpr1-explorer"
---
# KPR-1 Explorer APIs

Kasway exposes public KPR-1 explorer endpoints so wallets, customers, and support-free explorer UIs can inspect verified payment facts without merchant credentials.

The explorer is intentionally narrow: it reads persisted Kasway KPR-1 intent, observation, and settlement-credit records. It does not relay transactions, poll TN10, settle invoices, deliver webhooks, enqueue repair jobs, or mutate invoice/payment state.

## Lookup keys

You can look up the same KPR-1 payment facts by:

- intent id: `/api/explorer/kpr1/intents/{intentId}`
- payment request hash / canonical hash: `/api/explorer/kpr1/payment-requests/{canonicalHash}`
- observed transaction id: `/api/explorer/kpr1/transactions/{txId}`
- safe invoice public id: `/api/explorer/kpr1/invoices/{publicId}`

Transaction lookups accept optional `network` and `assetId` query filters when a transaction id may be ambiguous across rails.

## Public state language

Explorer responses normalize internal KPR-1 lifecycle data into wallet-safe states:

- `not_observed`: the intent is known, but no transaction has been submitted or observed.
- `submitted_unobserved`: Kasway has a submitted transaction id but no matching observation yet.
- `observed_unverified`: a transaction was observed but has not passed/finalized verification.
- `failed_verification`: persisted verifier facts indicate the transaction failed KPR-1 checks.
- `verified_pending_settlement`: outputs verified, but settlement credit or paid-invoice evidence is not complete.
- `settled`: settlement credit, settled observation, settled intent, or paid invoice evidence exists.
- `expired`: the intent expired before settlement.
- `unsupported`: the intent is in an unsupported state for explorer verification.

Reason codes are stable strings such as `intent_expired`, `amount_mismatch`, `script_hash_mismatch`, or `missing_required_merchant_net_output`.

## Required outputs and covenant facts

Responses include required output roles, addresses, amounts in sompi, and whether each output was observed and matched. Covenant fields include template id/version, script hash, and allowlisted compiled artifact metadata when available.

The default summary omits the full canonical intent. Wallets that need to validate the signed KPR-1 payload can call `/api/explorer/kpr1/intents/{intentId}/wallet-verification` or request `?variant=wallet` on lookup endpoints.

## Settlement proof (self-verifying)

The lookup endpoints above report Kasway's persisted view — their verified/settled flags echo stored records. For a stronger guarantee, the **settlement proof** endpoints re-derive the answer instead of trusting a stored flag:

- `/api/explorer/kpr1/intents/{intentId}/settlement-proof`
- `/api/explorer/kpr1/invoices/{publicId}/settlement-proof`

Each proof response:

- **Recomputes the canonical hash** from the stored signed intent and reports whether it matches the published `canonicalHash` (`proof.canonicalHashMatches`).
- **Re-verifies the ed25519 signature** over the unsigned canonical payload against the published signing public key (`proof.signature.verified`, with `proof.signature.publicKey` so you can repeat the check yourself offline).
- Surfaces the **config commitment** (`proof.configCommitment`) that was bound into the signed intent — see [What is KPR-1](https://docs.kasway.xyz/payments/what-is-kpr1#configuration-commitment).
- Returns the **on-chain settlement transaction** (`settlement.settlementTxId`, plus `releaseTxId`/`refundTxId`) and the covenant address, so anyone can independently confirm the outcome on any Kaspa node — custody and payout are enforced on-chain by the covenant, not by this response.

`proof.selfVerified` is `true` only when both the hash and the signature check out. Because the response includes the full canonical intent and the public key, a third party never has to trust Kasway's "paid" flag — they can reproduce every check.

## Privacy boundaries

Explorer responses never expose raw Lucid serialization, merchant user/store ids, numeric invoice ids, invoice metadata/items, external ids, customer PII, payer addresses, API keys, secrets, webhook data, or signed transaction payloads.

Invoice public id lookup returns only the same KPR-1 payment facts available from other lookup keys.

## Rate limits

Explorer endpoints are public and rate-limited. Responses include standard `X-RateLimit-*` headers, and exhausted buckets return `429 Too Many Requests` with `Retry-After`.

See the generated [KPR-1 Explorer API reference](https://docs.kasway.xyz/reference/kpr-1-explorer) for request and response schemas.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
