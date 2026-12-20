---
title: "KPR-1 Payment Flow"
description: "Understand how Kasway packages a KPR-1 payment request, guides wallet handoff, verifies required outputs, and advances settlement."
canonical_url: "https://docs.kasway.xyz/en/payments/kpr1-payment-flow"
---
# KPR-1 Payment Flow

> Understand how Kasway packages a KPR-1 payment request, guides wallet handoff, verifies required outputs, and advances settlement.

KPR-1 is the payment request flow Kasway uses to connect invoices, checkout screens, wallets, and settlement verification. It is not a plain address payment. It is a signed payment instruction that lets a wallet verify what the customer is being asked to pay before signing locally.

Use this page when you need to understand the lifecycle. If you first need a plain-language explanation of KPR-1 and covenants, read [KPR-1](https://docs.kasway.xyz/payments/what-is-kpr1). Use the [Checkout API reference](https://docs.kasway.xyz/reference/checkout) for exact fields, and use the [KPR-1 Explorer APIs](https://docs.kasway.xyz/payments/kpr1-explorer) to inspect public payment facts after a request is created.

## Lifecycle at a glance

```mermaid
sequenceDiagram
  participant Merchant as Merchant system
  participant Checkout as Checkout or POS
  participant Wallet as Customer wallet
  participant Kasway as Kasway API
  participant Network as Payment network

  Merchant->>Kasway: Create invoice
  Kasway-->>Merchant: Return invoice and paymentRequestUri
  Merchant-->>Checkout: Show checkout with KPR-1 QR
  Checkout-->>Wallet: Present paymentRequestUri
  Wallet->>Kasway: Fetch signed KPR-1 intent
  Kasway-->>Wallet: Return amount, expiry, network, and required outputs
  Wallet->>Wallet: Verify request and sign locally
  Wallet->>Network: Broadcast signed transaction
  Wallet->>Kasway: Submit txId or signed transaction
  Kasway->>Network: Observe transaction evidence
  Kasway->>Kasway: Verify covenant and required outputs
  Kasway-->>Merchant: Send invoice.paid webhook
```

## 1. Invoice creation returns a payment request

The merchant creates an invoice with [Create invoice](https://docs.kasway.xyz/reference/invoices#post-api-invoices) or [Create commerce invoice](https://docs.kasway.xyz/reference/commerce#post-api-commerce-invoices). The response includes the customer-facing invoice data and, when the payment flow is ready, `paymentRequestUri`.

Fee delegation is decided when the invoice is created. If `feeDelegation` is omitted or set to `merchant_subsidized`, the customer pays `subtotalAmount` and `serviceFeeAmount` is `0`. If `feeDelegation` is `customer_pays`, Kasway adds the platform fee as `serviceFeeAmount` and the customer pays `totalAmount`.

The checkout screen should encode `paymentRequestUri` as the QR code. It should not convert the payment into a plain address QR.

## 2. The QR points to signed payment instructions

The payment request tells the wallet where to fetch the signed intent and how to verify it. The fetched intent describes `totalAmount`, payment network, expiry, merchant display data, required merchant payout output, optional tax output, optional merchant split outputs, required Kasway fee output, and expected payment template.

This is the key distinction:

| Payload | What it gives the wallet |
| --- | --- |
| Plain address | A destination only. |
| `paymentRequestUri` | A verifiable payment request with amount, expiry, network, and required outputs. |

## 3. The wallet verifies before customer approval

The wallet fetches the intent from:

```http [KPR-1 intent request]
GET /api/checkout/invoices/:publicId/kpr1-intent
```

Before asking the customer to approve, the wallet should verify:

- The fetched intent matches the QR request.
- The signature is valid.
- The network and asset match the wallet context.
- The request has not expired.
- The required outputs can be preserved.
- The transaction can be built without changing the merchant payout, optional tax, optional split, or Kasway fee output.

See [Fetch KPR-1 payment intent](https://docs.kasway.xyz/reference/checkout#get-api-checkout-invoices-publicid-kpr1-intent) for the schema.

## 4. The wallet signs locally

Kasway coordinates the request and verifies the result, but it does not sign customer transactions. The wallet owns the local signing step.

After signing, the wallet can use either supported submission path:

```json [Self-broadcast submission]
{
  "txId": "kpr1_tx_001"
}
```

```json [Signed transaction relay submission]
{
  "txId": "kpr1_tx_002",
  "signedTransaction": {
    "signed": true
  },
  "allowOrphan": false
}
```

Both paths submit to:

```http [Submit KPR-1 payment]
POST /api/checkout/invoices/:publicId/kpr1-payments
```

Self-broadcast means the wallet sends the transaction to the network and gives Kasway the transaction id. Relay means the wallet still signs locally, then gives Kasway an already-signed transaction to relay. Neither path gives Kasway customer keys.

The Kasway Wallet follows this boundary: it signs locally, submits only `txId` or an already-signed transaction object, and includes tests that reject seed phrases, private keys, extended keys, or key references in API payloads. It uses the real Rusty Kaspa WASM SDK for signing and broadcast; package provenance and WebView behavior remain part of release diligence.

## 5. Kasway verifies observed payment before settlement

Wallet submission is not the same as settlement. Kasway must observe the payment and verify that it matches the invoice it issued.

Kasway fails closed when required conditions do not match. It does not silently accept underpayment, overpayment, missing outputs, wrong network, expired requests, or address-only fallback payments.

Verification covers:

- Expected network and asset.
- Invoice amount.
- Transaction id and observed transaction data.
- Payment template or script hash.
- Merchant payout output.
- Tax output when the merchant enabled tax splits.
- Split outputs when the merchant enabled split payments, up to 5 configured addresses.
- Kasway fee output.
- Confirmation policy.

## 6. Settlement produces the business signal

The payment lifecycle may include progress states such as `submitted`, `observed`, and `verified`. These are useful for wallet and operations visibility, but fulfillment should wait for the business outcome.

For merchant systems, the normal fulfillment signal is `invoice.paid`. Checkout screens can complete when `checkoutState` is `paid`.

## Related pages

- [KPR-1](https://docs.kasway.xyz/payments/what-is-kpr1) for a plain-language explanation of KPR-1, covenants, and merchant settlement.
- [Tax and Split Outputs](https://docs.kasway.xyz/payments/tax-splits) for optional tax and split output behavior.
- [POS Integration](https://docs.kasway.xyz/payments/pos-integration) for checkout display rules.
- [Wallet Conformance](https://docs.kasway.xyz/payments/wallet-conformance) for wallet implementation requirements.
- [Errors and Statuses](https://docs.kasway.xyz/operations/errors-and-statuses) for state meanings.
- [Webhooks and Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) for fulfillment and replay.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
