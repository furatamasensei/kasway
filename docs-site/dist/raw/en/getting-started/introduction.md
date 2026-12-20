---
title: "Introduction"
description: "Understand what Kasway serves, who it is for, and how its payment, settlement, dispute, and integration features fit together."
canonical_url: "https://docs.kasway.xyz/en/getting-started/introduction"
---
# Introduction

> Understand what Kasway serves, who it is for, and how its payment, settlement, dispute, and integration features fit together.

Kasway is the API layer behind a merchant payment platform. It is a **Kaspa payment rail**: it helps merchants create invoices, guide customers through payment, verify settlement on-chain, settle or dispute the funds, and notify merchant systems by webhook.

Kasway is not only a checkout API. Its core job is to turn payment activity into records a business can act on: invoices, checkout states, payment observations, on-chain settlement, dispute outcomes, and webhook events.

## Where Kasway fits

Kasway sits between merchant commerce systems and wallet-based customer payments. It does not hold customer funds or merchant payout keys. Funds settle into an on-chain **covenant** that only the Kaspa network enforces. Kasway packages payment requests, coordinates wallet handoff, verifies settlement, and returns business-ready signals for fulfillment.

```mermaid
sequenceDiagram
  participant User as Customer or user
  participant Merchant as Merchant checkout
  participant Business as Business systems
  participant Kasway as Kasway API
  participant Wallet as User wallet
  participant Network as Payment network

  Business->>Kasway: Configure merchant account, payouts, catalog, and API access
  Merchant->>Kasway: Create invoice for an order
  Kasway-->>Merchant: Return checkout state and paymentRequestUri
  Merchant-->>User: Show wallet-ready payment request
  User->>Wallet: Approve payment locally
  Wallet->>Kasway: Fetch signed KPR-1 payment intent
  Kasway-->>Wallet: Return verifiable amount, expiry, network, and required outputs
  Wallet->>Network: Sign locally and broadcast payment
  Wallet->>Kasway: Submit transaction proof
  Kasway->>Network: Observe and verify settlement on-chain
  Kasway-->>Business: Send paid status and webhooks
  Business-->>Merchant: Fulfill, release, or dispute the order
```

## What Kasway serves

Kasway serves merchant commerce and payment settlement. It connects the moment a merchant asks for payment with the on-chain outcome that decides whether an order can be fulfilled, released, refunded, or disputed.

The main lifecycle is:

1. A merchant or integration creates an invoice.
2. Checkout shows a wallet-ready payment request.
3. The customer pays from a compatible wallet.
4. Kasway observes and verifies the payment on-chain.
5. The payment settles into the covenant and the invoice is marked paid.
6. Merchant systems receive webhook notifications.
7. The covenant is released, refunded, mutually settled, or escalated to a dispute.

## Who Kasway is for

Kasway is built for several roles working on the same payment lifecycle:

| Audience | What they need from Kasway |
| --- | --- |
| Merchant developers | API keys, commerce invoice APIs, checkout reads, webhook events, and exact endpoint contracts. |
| Merchant owners and admins | Setup, stores, catalog management, invoices, and payment status visibility. |
| POS and checkout teams | A clear payment request, customer-safe checkout state, and cashier guidance. |
| Wallet teams | KPR-1 request parsing, signed intent verification, local signing, and safe payment proof submission. |
| Operators | Invoice status, webhook replay, and covenant release, refund, and dispute workflows. |

## Key features

### Merchant setup and access

Kasway provides merchant authentication, API keys, stores, and merchant payment setup. Merchant-owned payout configuration is part of this foundation because checkout should not decide where merchant funds are paid.

### Catalog, invoices, and checkout

Merchants can manage collections, inventory, media, POS categories, currencies, and invoice creation. Public checkout endpoints expose customer-safe invoice state, while commerce endpoints let integrations create and read invoices without exposing internal data.

### KPR-1 wallet payment handoff

Kasway uses KPR-1 payment requests for the active non-custodial payment flow. Checkout renders `paymentRequestUri`, wallets fetch and verify signed payment intents, customers sign locally, and Kasway verifies the observed payment before treating the invoice as paid.

### Settlement and webhooks

Kasway records payment observations and covenant settlement, then fires webhook events (like `invoice.paid`) so merchant systems fulfill from verified outcomes instead of weak signals such as screenshots or unverified transaction ids. Deliveries are signed, retried, and replayable.

### Disputes and escrow

KPR-1 payments settle into an on-chain covenant that holds funds until they are released, refunded, or resolved. When buyer and seller disagree, resolution escalates through tiers — bilateral mutual settlement and an M-of-N arbiter panel — without making Kasway the sole arbiter. See [Dispute Resolution](https://docs.kasway.xyz/payments/dispute-resolution).

### Recurring billing and regional pricing

Kasway supports subscription plans, customers, and recurring invoices, plus country-aware regional pricing so merchants can charge the right amount per market.

## Mission

Kasway's mission is to make non-custodial Kaspa payment acceptance operationally reliable for merchants.

That means Kasway does not try to own customer funds or merchant payout keys. Instead, it coordinates payment requests, verifies observed payments on-chain, settles them through the covenant, and gives each team enough information to make the right business decision.

## Vision

Kasway's vision is trusted merchant payment infrastructure that connects checkout, wallet handoff, on-chain settlement, disputes, and webhooks in one coherent payment lifecycle.

The goal is for a merchant to know not only that a customer attempted to pay, but whether the invoice was actually paid on-chain, where the escrowed funds went, and what downstream systems were notified.

## Where to go next

- [Tutorial](https://docs.kasway.xyz/getting-started/tutorial) for a first payment walkthrough.
- [KPR-1 Payment Flow](https://docs.kasway.xyz/payments/kpr1-payment-flow) for the payment lifecycle.
- [Dispute Resolution](https://docs.kasway.xyz/payments/dispute-resolution) for escrow release and dispute tiers.
- [POS Integration](https://docs.kasway.xyz/payments/pos-integration) for checkout and cashier behavior.
- [Wallet Conformance](https://docs.kasway.xyz/payments/wallet-conformance) for wallet requirements.
- [Webhooks and Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) for fulfillment and notifications.
- [API Reference](https://docs.kasway.xyz/reference) for exact endpoint contracts.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
