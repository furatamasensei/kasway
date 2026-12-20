---
title: "Platform Fee"
description: "Understand Kasway's platform fee, what it pays for, and how it differs from network fees."
canonical_url: "https://docs.kasway.xyz/en/getting-started/fee-explanation"
---
# Platform Fee

> Understand Kasway's platform fee, what it pays for, and how it differs from network fees.

Kasway should be clear about how it survives. This page explains the platform fee itself: how it is calculated, what it pays for, and how it differs from network fees.

<callout color="neutral" icon="i-lucide-info">

This page explains Kasway's fee model. It is not a pricing contract, tax advice, or guarantee that every future payment program will use the same fee.

</callout>

## Fee model

Kasway charges `0.3% + 0.2 KAS` per transaction.

The percentage component is based on the transaction amount. The fixed `0.2 KAS` component is charged per transaction.

For example, on a `100 KAS` payment, the Kasway platform fee is `0.5 KAS`:

| Component | Calculation | Fee |
| --- | --- | --- |
| Percentage fee | `0.3%` of `100 KAS` | `0.3 KAS` |
| Fixed fee | Per transaction | `0.2 KAS` |
| Total platform fee | `0.3 KAS + 0.2 KAS` | `0.5 KAS` |

The important point is that the fee should be visible and understandable. Merchants should know what Kasway charges, and customers should not be led through a payment flow that hides material payment information.

## What the fee pays for

The platform fee supports the payment processor and the operational work around it:

- Maintaining the Kasway API and payment processor.
- Signing and serving wallet-facing KPR-1 payment intents.
- Verifying settlement on-chain before invoices are treated as paid.
- Operating webhook delivery, covenant settlement, and dispute resolution.
- Continuing product development, documentation, support, and infrastructure.

## Network fees are separate

Network fees are separate from the Kasway platform fee. They are part of the underlying blockchain transaction and are not Kasway revenue.

Do not describe network fees as Kasway revenue, and do not merge them into Kasway's service fee. Wallets and checkout surfaces should keep the distinction clear when showing payment costs.

## What to read next

- [Fee Delegation](https://docs.kasway.xyz/payments/fee-delegation) explains the payment feature that chooses who carries the platform fee.
- [KPR-1 Payment Flow](https://docs.kasway.xyz/payments/kpr1-payment-flow) explains the wallet-facing payment lifecycle and required outputs.
- [Webhooks and Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) explains how paid outcomes are verified and delivered to merchant systems.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
