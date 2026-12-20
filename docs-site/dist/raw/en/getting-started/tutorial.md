---
title: "Tutorial"
description: "Complete a first Kasway payment journey from merchant setup through invoice creation, checkout display, wallet handoff, and verified settlement."
canonical_url: "https://docs.kasway.xyz/en/getting-started/tutorial"
---
# Tutorial

> Complete a first Kasway payment journey from merchant setup through invoice creation, checkout display, wallet handoff, and verified settlement.

This tutorial walks through the first Kasway payment. It is written for an implementer who needs to understand the whole path before wiring every endpoint into an application.

By the end, you should know what must be configured, what the checkout screen should display, what the wallet verifies, and which signal lets a merchant fulfill an order.

## Before you start

You need:

- A merchant account with access to Kasway APIs.
- A merchant-owned Kaspa payout address.
- A way to create invoices from a dashboard, POS, or commerce integration.
- A checkout or POS screen that can render a QR code.
- A KPR-1 compatible wallet for the customer payment path.

For exact request and response contracts, keep the generated [API Reference](https://docs.kasway.xyz/reference) open while following this tutorial.

## 1. Configure the merchant payout address

Kasway needs a payout address owned by the merchant before invoices can become payable. The merchant controls this address. Kasway does not own it and cannot spend from it.

Store the address with merchant setup:

```json [Merchant setup request]
{
  "kaspa": {
    "mainAddress": "kaspatest:merchant-address-0001"
  }
}
```

Use `POST /api/setup` for the first setup record or `PUT /api/setup` to update an existing one.

See [Create merchant setup](https://docs.kasway.xyz/reference/setup#post-api-setup), [Update merchant setup](https://docs.kasway.xyz/reference/setup#put-api-setup), and [Get merchant setup](https://docs.kasway.xyz/reference/setup#get-api-setup) for the exact contract.

<callout color="neutral" icon="i-lucide-shield-check">

Do this during merchant onboarding. Checkout screens should not decide where merchant funds are paid.

</callout>

## 2. Create an invoice

An invoice is the business request for payment. It contains the amount, items, merchant identity, public checkout id, and payment details the customer will use.

Merchant dashboards can create invoices with:

```http [Create merchant invoice]
POST /api/invoices
```

Commerce integrations can create customer-safe invoices with:

```http [Create commerce invoice]
POST /api/commerce/invoices
```

See [Create invoice](https://docs.kasway.xyz/reference/invoices#post-api-invoices) and [Create commerce invoice](https://docs.kasway.xyz/reference/commerce#post-api-commerce-invoices) for fields and examples.

By default, the merchant subsidizes Kasway platform fees. In that mode, the customer pays the invoice amount as-is and `serviceFeeAmount` is `0`.

To pass the platform fee to the customer, create the invoice with `feeDelegation: "customer_pays"`:

```json [Customer-paid service fee]
{
  "feeDelegation": "customer_pays",
  "items": [{ "name": "Order total", "quantity": 1, "unitAmount": "100000000" }]
}
```

The invoice response includes `subtotalAmount`, `serviceFeeAmount`, and `totalAmount`. Use `subtotalAmount` as the requested merchant amount, `serviceFeeAmount` as the visible customer service fee, and `totalAmount` as the amount the customer must approve.

If the merchant uses regional pricing for inventory-backed items, collect the customer's selected country before invoice creation and send `customerCountryCode`, for example `"US"`. Kasway resolves exact-country prices server-side, optionally falls back to the default inventory price only when the store allows it, and snapshots the resolved country/source on the invoice. Do not send `unitAmount` for inventory-backed items.

## 3. Render the checkout QR from `paymentRequestUri`

When the invoice supports the active Kasway payment flow, the response includes `paymentRequestUri`. Render that value as the QR code or wallet link.

The public payment contract is the signed request URI plus the fetched KPR-1 intent. Render the request URI, because it includes the signed payment instructions, required outputs, expiry, and network.

The checkout screen should also show:

- Requested amount, service fee when present, and total amount due.
- Merchant or store label.
- Expiry state when available.
- A clear waiting state while the payment is pending.

## 4. Poll the public checkout status

The checkout or POS screen should poll the public checkout invoice endpoint:

```http [Checkout status request]
GET /api/checkout/invoices/:publicId
```

See [Get public checkout invoice](https://docs.kasway.xyz/reference/checkout#get-api-checkout-invoices-publicid) for the response schema.

Use `checkoutState` for the primary customer-facing display:

| Checkout state | What the screen should do |
| --- | --- |
| `awaiting_payment` | Show the QR and wait for the customer. |
| `confirming_payment` | Keep the sale pending and avoid creating a duplicate invoice automatically. |
| `paid` | Complete the sale or show the receipt. |
| `expired` | Stop showing the old QR as payable. |
| `cancelled` | Stop the payment flow because the merchant cancelled the invoice. |
| `unavailable` | Route to support instead of treating the invoice as paid. |

## 5. Let the wallet verify and sign locally

After the customer scans the QR, the wallet fetches the signed KPR-1 intent:

```http [KPR-1 intent request]
GET /api/checkout/invoices/:publicId/kpr1-intent
```

The wallet verifies the request, shows the customer what will be paid, and signs locally. Kasway does not receive the customer's private keys and does not sign for the customer.

The wallet then submits proof through:

```http [Submit wallet payment]
POST /api/checkout/invoices/:publicId/kpr1-payments
```

See [Fetch KPR-1 payment intent](https://docs.kasway.xyz/reference/checkout#get-api-checkout-invoices-publicid-kpr1-intent) and [Submit KPR-1 wallet transaction](https://docs.kasway.xyz/reference/checkout#post-api-checkout-invoices-publicid-kpr1-payments) for the exact wallet-facing schema.

## 6. Fulfill only after verified settlement

A submitted transaction id is progress, not final settlement. Kasway still needs to observe the payment and verify that it matches the invoice.

Kasway checks the expected network, asset, invoice amount, payment template, merchant payout output, Kasway fee output, and confirmation policy. When those checks pass, Kasway can mark the invoice paid and send webhook notifications.

Use `invoice.paid` or the paid checkout state as the normal fulfillment signal. Do not fulfill from wallet submission alone, a customer screenshot, or an unverified transaction id.

## What to read next

- [Legal and Compliance Disclosure](https://docs.kasway.xyz/getting-started/legal-disclosure) explains GDPR status, jurisdiction restrictions, and crypto payment risks before production use.
- [Source Model](https://docs.kasway.xyz/getting-started/source-model) explains what is source-available and what remains closed source.
- [Platform Fee](https://docs.kasway.xyz/getting-started/fee-explanation) explains Kasway's platform fee amount and what it pays for.
- [Fee Delegation](https://docs.kasway.xyz/payments/fee-delegation) explains the payment feature that chooses who carries the platform fee.
- [Regional Pricing](https://docs.kasway.xyz/payments/regional-pricing) explains customer-selected country pricing, fallback policy, and invoice snapshots.
- [KPR-1 Payment Flow](https://docs.kasway.xyz/payments/kpr1-payment-flow) explains the lifecycle and trust boundaries.
- [POS Integration](https://docs.kasway.xyz/payments/pos-integration) shows how to build cashier-safe checkout behavior.
- [Wallet Conformance](https://docs.kasway.xyz/payments/wallet-conformance) lists wallet verification requirements.
- [Webhooks and Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) explains fulfillment and replay.
- [API Reference](https://docs.kasway.xyz/reference) contains exact endpoint contracts.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
