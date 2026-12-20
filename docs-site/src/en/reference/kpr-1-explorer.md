---
title: "KPR-1 Explorer"
description: "Public, read-only, privacy-filtered KPR-1 payment fact lookups for explorers and wallet verification."
---
# KPR-1 Explorer


This page contains the exact API contract for the KPR-1 Explorer endpoints. Each endpoint section includes request fields, headers, examples, and response schemas.

Explorer responses are public payment facts only. They are read-only, rate-limited, and intentionally omit merchant-only invoice metadata, secrets, and raw settlement internals.

<a id="get-api-explorer-kpr1-intents-intentid"></a>

## Look up KPR-1 payment facts by intent id

<ApiOperation operation-id="get-api-explorer-kpr1-intents-intentid"></ApiOperation>

<a id="get-api-explorer-kpr1-intents-intentid-wallet-verification"></a>

## Get wallet verification data for a KPR-1 intent

<ApiOperation operation-id="get-api-explorer-kpr1-intents-intentid-wallet-verification"></ApiOperation>

<a id="get-api-explorer-kpr1-payment-requests-canonicalhash"></a>

## Look up KPR-1 payment facts by canonical request hash

<ApiOperation operation-id="get-api-explorer-kpr1-payment-requests-canonicalhash"></ApiOperation>

<a id="get-api-explorer-kpr1-transactions-txid"></a>

## Look up KPR-1 payment facts by transaction id

<ApiOperation operation-id="get-api-explorer-kpr1-transactions-txid"></ApiOperation>

<a id="get-api-explorer-kpr1-invoices-publicid"></a>

## Look up public-safe KPR-1 payment facts by invoice public id

<ApiOperation operation-id="get-api-explorer-kpr1-invoices-publicid"></ApiOperation>

<a id="get-api-explorer-kpr1-settlement-proof"></a>

## Get a self-verifying settlement proof

`GET /api/explorer/kpr1/intents/{intentId}/settlement-proof`
`GET /api/explorer/kpr1/invoices/{publicId}/settlement-proof`

Public, read-only, rate-limited. Unlike the lookups above (which echo stored status), the settlement proof **recomputes** its verdict so a third party never has to trust a Kasway flag. See the concept guide: [Settlement proof](/en/payments/kpr1-explorer#settlement-proof-self-verifying).

Response shape:

```json
{
  "lookup": { "type": "invoice_public_id", "value": "inv_...", "matched": true },
  "payment": { "rail": "kpr1_covenant", "intentId": "kpr1_...", "network": "tn10", "assetId": "KAS", "amountSompi": "100000000", "grossSompi": "100000000" },
  "proof": {
    "canonicalHash": "<hex>",
    "recomputedCanonicalHash": "<hex>",
    "canonicalHashMatches": true,
    "signature": { "alg": "ed25519", "keyId": "kpr1-key-1", "publicKey": "<base64>", "publicKeyEncoding": "base64-raw-ed25519", "verified": true },
    "configCommitment": "<hex>",
    "selfVerified": true,
    "canonicalIntent": { "...": "the full signed KPR-1 intent" }
  },
  "settlement": {
    "outcome": "settled",
    "covenantState": "released",
    "covenantAddress": "kaspatest:...",
    "scriptHash": "<hex>",
    "settlementTxId": "<kaspa tx id>",
    "releaseTxId": "<kaspa tx id>",
    "refundTxId": null,
    "settledAt": "2026-07-13T...",
    "note": "settlementTxId is a Kaspa transaction — verify it against any Kaspa node/explorer."
  }
}
```

`proof.selfVerified` is `true` only when `canonicalHashMatches` and `signature.verified` are both true. Unknown lookups return `404 KPR1_EXPLORER_NOT_FOUND`.

