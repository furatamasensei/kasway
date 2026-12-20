---
title: "Fee Delegation"
description: "Configure whether a merchant absorbs the Kasway platform fee or shows it as a customer-paid service fee during payment."
canonical_url: "https://docs.kasway.xyz/en/payments/fee-delegation"
---
# Fee Delegation

> Configure whether a merchant absorbs the Kasway platform fee or shows it as a customer-paid service fee during payment.

Fee delegation is a payment feature. It controls who carries the Kasway platform fee for a specific invoice payment.

Use it when checkout must decide whether the customer sees only the requested invoice amount or sees the requested amount plus a separate service fee.

<callout color="neutral" icon="i-lucide-info">

This page explains the fee delegation feature. For the fee amount and what it pays for, read [Platform Fee](https://docs.kasway.xyz/getting-started/fee-explanation).

</callout>

## How fee delegation affects checkout

```mermaid
sequenceDiagram
  participant Merchant
  participant Kasway
  participant Checkout
  participant Customer

  Merchant->>Kasway: Create invoice and choose who pays the fee
  alt Merchant pays the fee
    Kasway-->>Checkout: Show the original price
  else Customer pays the fee
    Kasway-->>Checkout: Show price + service fee
  end
  Checkout-->>Customer: Show the total before payment
  Customer->>Checkout: Pay the shown total
  Kasway-->>Merchant: Confirm when payment is verified
```

## Available modes

The default behavior is **merchant subsidizes fees**. In this mode, the customer pays the requested payment amount as-is. Kasway still charges the platform fee, but the merchant absorbs it from the settlement outcome instead of adding it to the customer total.

Merchants can also choose **customer pays fees** by creating an invoice with `feeDelegation` set to `customer_pays`. In this mode, Kasway adds the platform fee to the requested payment amount as a visible service fee. Checkout should show the requested amount, the service fee, and the total due before the customer approves payment.

To keep the default behavior, omit `feeDelegation` or set it to `merchant_subsidized`.

## Checkout totals

For example, with a requested payment amount of `100 KAS`:

| Fee mode | Requested amount | Service fee shown to customer | Total due from customer |
| --- | --- | --- | --- |
| Merchant subsidizes fees | `100 KAS` | `0 KAS` | `100 KAS` |
| Customer pays fees | `100 KAS` | `0.7 KAS` | `100.7 KAS` |

The exact customer total should be calculated before payment display so the customer sees the amount they are approving.

## Implementation behavior

Fee delegation is decided when the invoice is created. It affects the invoice totals returned by the API and the checkout amount that wallets are asked to pay.

- Use `merchant_subsidized` when the merchant wants the customer to pay only the requested invoice amount.
- Use `customer_pays` when the merchant wants checkout to show the Kasway fee as `serviceFeeAmount` on top of `subtotalAmount`.
- Keep network fees separate from Kasway service fees. Network fees are part of the underlying blockchain transaction, not this feature.

## What to read next

- [Platform Fee](https://docs.kasway.xyz/getting-started/fee-explanation) explains Kasway's platform fee amount and what it pays for.
- [Tax Splits](https://docs.kasway.xyz/payments/tax-splits) explains optional merchant-controlled tax outputs.
- [KPR-1 Payment Flow](https://docs.kasway.xyz/payments/kpr1-payment-flow) explains the wallet-facing payment lifecycle and required outputs.
- [Webhooks and Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) explains how paid outcomes are verified and delivered to merchant systems.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
