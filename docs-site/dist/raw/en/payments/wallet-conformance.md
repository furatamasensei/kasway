---
title: "Wallet Conformance"
description: "Implement wallet behavior for Kasway KPR-1 requests, including QR parsing, intent verification, local signing, safe submission, and fixture-based tests."
canonical_url: "https://docs.kasway.xyz/en/payments/wallet-conformance"
---
# Wallet Conformance

> Implement wallet behavior for Kasway KPR-1 requests, including QR parsing, intent verification, local signing, safe submission, and fixture-based tests.

This how-to guide is for wallet teams. It describes the minimum behavior a wallet needs to pay a Kasway KPR-1 request safely. Wallets can also use the [KPR-1 Explorer APIs](https://docs.kasway.xyz/payments/kpr1-explorer) for read-only public verification after submission.

A compatible wallet reads the payment request, verifies the signed intent, shows the customer what will be paid, signs locally, and submits proof. It fails closed when it cannot preserve the request.

## 1. Parse the QR as a payment request

The QR contains `paymentRequestUri`. Treat it as a KPR-1 payment request, not as a plain address.

The request points to wallet-readable payment instructions and includes verification context. A wallet that only supports address payments should reject the request clearly instead of downgrading it.

## 2. Fetch the signed intent

Fetch the intent from:

```http [KPR-1 intent request]
GET /api/checkout/invoices/:publicId/kpr1-intent
```

See [Fetch KPR-1 payment intent](https://docs.kasway.xyz/reference/checkout#get-api-checkout-invoices-publicid-kpr1-intent) for the exact response schema.

The intent describes the invoice amount, network, asset, expiry, merchant display information, payment template, and required outputs.

## 3. Verify before asking for approval

Before showing the approval screen, verify:

- The fetched intent matches the QR request.
- The signature is valid for the advertised key.
- The request has not expired.
- The network and asset match the wallet context.
- The required merchant payout, optional tax, and Kasway fee outputs are present when included in the intent.
- The wallet can build the transaction without changing required outputs.

If any of these checks fail, stop the payment. Do not change the destination, remove outputs, switch network, or convert the request into a plain address transfer.

## 4. Show the customer what will be signed

The wallet approval screen should make the payment inspectable. At minimum, show:

- Merchant name or display label.
- Total amount.
- Payment network and asset.
- Merchant payout output.
- Tax output when present.
- Kasway fee output.
- Expiry or no-longer-payable state when relevant.

Hiding the required outputs behind one generic payment line makes the payment harder to verify and can mask a broken transaction.

## 5. Sign locally and submit proof

The customer wallet signs locally. Kasway does not receive customer private keys.

After signing, submit one of the supported payloads to:

```http [Submit KPR-1 wallet payment]
POST /api/checkout/invoices/:publicId/kpr1-payments
```

For wallet self-broadcast, submit the transaction id:

```json [Wallet-submitted transaction id]
{
  "txId": "kpr1_tx_001"
}
```

For relay, submit an already-signed transaction payload:

```json [Signed transaction relay]
{
  "txId": "kpr1_tx_002",
  "signedTransaction": {
    "signed": true
  },
  "allowOrphan": false
}
```

See [Submit KPR-1 wallet transaction](https://docs.kasway.xyz/reference/checkout#post-api-checkout-invoices-publicid-kpr1-payments) for accepted fields and responses.

## 6. Test with the conformance fixture

Use the fixture at [`/fixtures/kpr1-wallet-conformance-v1.json`](https://docs.kasway.xyz/fixtures/kpr1-wallet-conformance-v1.json) to test wallet behavior.

The fixture includes:

- Signed canonical intent JSON.
- Expected intent hash.
- A full `kaspa-payment:v1` QR URI.
- Valid required outputs.
- Invalid examples for missing fee output, wrong merchant amount, wrong script hash, and missing tax output when tax is required.
- QR parser negative cases for wrong scheme, missing hash, non-HTTPS request URLs, a request network that doesn't match the active network, and expired hints.
- Signature verification examples for valid and tampered data.
- Wallet display expectations, safe submit payload examples, and a wallet-verification explorer response sample.

Your test suite should prove both positive and negative behavior: valid requests can be paid, and invalid or unsupported requests stop before signing.

## Mobile wallet baseline

The Kasway mobile wallet is maintained in its own codebase and is branded **Kasway Wallet**. It is an Ionic Vue + Capacitor wallet with a network switcher — Testnet 10 (default) and Mainnet — and uses the real Rusty Kaspa WASM SDK for key derivation, transaction construction, signing, and broadcast.

For this baseline:

- The scan/import flow accepts KPR-1 requests only. It must never downgrade to a plain Kaspa address transfer.
- The wallet verifies hash binding, canonical JSON, Ed25519 signature metadata, the request network + asset against the active network (Testnet 10/TKAS or Mainnet/KAS), expiry, approved template, script hash, and required outputs before the approval screen.
- Signing is local to the wallet. Kasway receives only a `txId` or an already-signed transaction payload; seed phrases, private keys, extended keys, and key references must not be serialized to Kasway APIs.
- Web/dev storage is fixture-only and must not enable real custody.
- The wallet uses the real Rusty Kaspa WASM SDK (no mocks).
- Explorer lookups are read-only post-submit status aids, not a signing authority.

## Browser extension wallet baseline

The Kasway browser extension is maintained in its own codebase and is branded **Kasway Extension Wallet**. It is a Chromium MV3 WXT + Vue + TypeScript wallet. Like the mobile wallet, it offers a Testnet 10 (default) + Mainnet network switcher and uses the real Rusty Kaspa WASM signer (enabled by default). The popup carries the selected network on every RPC envelope; the key-isolated worker applies it (the worker has no `localStorage`).

Extension wallets have a different security boundary from native mobile wallets. The extension baseline requires:

- Minimal manifest permissions: `storage` plus narrow Kasway/localhost host permissions for the MVP. Do not request `<all_urls>` or broad provider permissions.
- Content scripts detect only explicit KPR-1 payment requests from approved origins and user gestures. They must not expose storage, seeds, private keys, or raw signing APIs to pages.
- Background/service-worker code owns URI parsing, intent fetch, verification, approval sessions, nonce/replay checks, encrypted vault access, transaction construction, signing orchestration, safe submit, and explorer status reads.
- Popup UI renders only verified background session data. It must show the active network (Testnet 10 / Mainnet), merchant, total, asset, expiry, merchant net output, optional tax output, Kasway fee output, and verification checks before approval.
- Runtime message schemas must reject unknown message versions/types, untrusted origins, missing user gestures, stale sessions, replayed display nonces, and generic raw-sign/provider requests.
- Seed/private-key material remains encrypted in extension storage and decrypted only in background-controlled memory while unlocked. Lock on startup, service-worker restart, explicit lock, timeout, and failed unlock threshold.
- No general Kaspa provider API, no plain-address fallback, and no arbitrary merchant scripts are in scope. (The wallet does expose a network switcher, but only KPR-1 signed requests are payable — never raw provider calls.)
- The extension uses the same conformance fixture and Explorer wallet-verification responses as the mobile wallet. Extension-specific fixture sections document message-boundary, permission, storage, detection, and build expectations.
- The real Rusty Kaspa WASM signer is enabled by default.

## Wallet checklist

- Parse `paymentRequestUri` as KPR-1.
- Fetch and verify the signed intent.
- Verify hash, signature, network, asset, expiry, and required outputs, including tax when present.
- Show customer-readable payment details before approval.
- Sign locally.
- Submit either `txId` or an already-signed transaction.
- Fail closed when the request cannot be verified or paid safely.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
