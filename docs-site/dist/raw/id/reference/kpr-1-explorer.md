---
title: "KPR-1 Explorer API"
description: "Pencarian fakta pembayaran KPR-1 yang publik, hanya-baca, dan terfilter privasi untuk explorer dan verifikasi wallet."
canonical_url: "https://docs.kasway.xyz/id/reference/kpr-1-explorer"
---
# KPR-1 Explorer API

> Pencarian fakta pembayaran KPR-1 yang publik, hanya-baca, dan terfilter privasi untuk explorer dan verifikasi wallet.

Halaman ini berisi kontrak API persis untuk endpoint KPR-1 Explorer. Setiap bagian endpoint mencakup field request, header, contoh, dan skema response.

Respons explorer hanya berisi fakta pembayaran publik. Bersifat hanya-baca, dibatasi rate, dan sengaja menghilangkan metadata invoice khusus merchant, rahasia, dan internal settlement mentah.

[](undefined)

## Look up KPR-1 payment facts by intent id

<api-operation operation-id="get-api-explorer-kpr1-intents-intentid">



</api-operation>

[](undefined)

## Get wallet verification data for a KPR-1 intent

<api-operation operation-id="get-api-explorer-kpr1-intents-intentid-wallet-verification">



</api-operation>

[](undefined)

## Look up KPR-1 payment facts by canonical request hash

<api-operation operation-id="get-api-explorer-kpr1-payment-requests-canonicalhash">



</api-operation>

[](undefined)

## Look up KPR-1 payment facts by transaction id

<api-operation operation-id="get-api-explorer-kpr1-transactions-txid">



</api-operation>

[](undefined)

## Look up public-safe KPR-1 payment facts by invoice public id

<api-operation operation-id="get-api-explorer-kpr1-invoices-publicid">



</api-operation>

[](undefined)

## Dapatkan bukti settlement yang self-verifying

`GET /api/explorer/kpr1/intents/{intentId}/settlement-proof``GET /api/explorer/kpr1/invoices/{publicId}/settlement-proof`

Publik, hanya-baca, dibatasi rate. Berbeda dari lookup di atas (yang menggemakan status tersimpan), bukti settlement **menghitung ulang** verdict-nya sehingga pihak ketiga tidak perlu mempercayai flag Kasway. Lihat panduan konsep: [Bukti settlement](https://docs.kasway.xyz/payments/kpr1-explorer#bukti-settlement-self-verifying).

Bentuk response:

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
    "canonicalIntent": { "...": "signed KPR-1 intent lengkap" }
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
    "note": "settlementTxId adalah transaksi Kaspa — verifikasi terhadap node/explorer Kaspa mana pun."
  }
}
```

`proof.selfVerified` bernilai `true` hanya bila `canonicalHashMatches` dan `signature.verified` sama-sama true. Lookup yang tidak dikenal mengembalikan `404 KPR1_EXPLORER_NOT_FOUND`.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
