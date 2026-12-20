---
title: "Recurring Subscriptions"
description: "Collect recurring payments with Kasway through automatic cycle invoices paid at checkout, or wallet autopay from a non-custodial Subscription Pocket."
---
# Recurring Subscriptions


Recurring subscriptions let a merchant bill a customer on a fixed interval. Kasway supports two ways to collect each billing cycle:

| Payment mode        | How the cycle gets paid                                                                                                                                                         |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `recurring_invoice` | Kasway automatically issues a normal invoice when each cycle falls due. The customer pays it through the usual checkout or POS flow.                                              |
| `wallet_autopay`    | The customer activates autopay once from the Kasway mobile wallet — a **Subscription Pocket** — funds it, and Kasway collects each cycle automatically. Kasway never holds the customer's keys. |

Use this page when you need to understand the model and lifecycle. Use the [Subscriptions API reference](/en/reference/subscriptions) for exact fields and request bodies.

::: info
Merchant customer subscriptions are different from Kasway store entitlements. This page covers merchant-created customer billing plans. For the one included store, paid additional stores, `storeId`, KAS/Stripe provider normalization, disabled/grace behavior, and setup clone/copy/sync safety, see [Multi-Store Subscriptions](/en/payments/multi-store-subscriptions).
:::

## Model at a glance

| Object                | Purpose                                                                                                      |
| --------------------- | ------------------------------------------------------------------------------------------------------------ |
| Subscription plan     | The reusable commercial terms: amount, network, asset, interval, and optional invoice expiry window.         |
| Subscription customer | The merchant's customer record for recurring billing, with optional external id, email, name, and metadata.  |
| Subscription          | The active enrollment that ties one customer to one plan snapshot and tracks the schedule state.              |
| Subscription cycle    | One billing period for one subscription. A cycle moves through pending, invoiced, paid, or past due.          |
| Invoice               | The payable artifact created for a cycle. Paid at checkout or POS, or collected from a Subscription Pocket.   |

One important detail: a subscription snapshots the plan when it is created. If the merchant later updates the plan amount or interval, existing subscriptions keep the original snapshot. New subscriptions use the updated plan.

## 1. Define the commercial terms once

Create a plan with [Create subscription plan](/en/reference/subscriptions#post-api-commerce-subscription-plans). A plan sets:

- The recurring amount as an atomic string.
- The payment network and asset.
- The billing interval as day, week, month, or year plus an interval count.
- An optional invoice expiry window for each generated cycle invoice.

Plans are fixed-price. There are no trials, prorations, metered usage, or discounts in the subscription layer. Store-level tax and split settings apply to each cycle invoice the same way they apply to any other invoice.

## 2. Enroll a customer into a subscription

Create or reuse a customer with [Create subscription customer](/en/reference/subscriptions#post-api-commerce-subscription-customers), then create the subscription with [Create subscription](/en/reference/subscriptions#post-api-commerce-subscriptions).

Each subscription requires a customer, either by:

- Passing `customerPublicId` for an existing subscription customer.
- Passing an inline `customer` object and letting Kasway create the customer record.

`paymentMode` defaults to `recurring_invoice`. A subscription also switches to `wallet_autopay` automatically when the customer activates a Subscription Pocket for it.

If `startsAt` is omitted or set to the current time, the first cycle invoice is created immediately. If `startsAt` is in the future, Kasway waits until that UTC billing time. Schedules are evaluated in UTC; for month and year intervals, calendar rollover follows the last valid day when a shorter month does not contain the original anchor day.

## 3. Mode 1: recurring invoices

With `recurring_invoice`, Kasway issues invoices on schedule — the merchant does not have to call anything per cycle:

- When a cycle falls due, Kasway creates a normal invoice linked back to `subscriptionId` and `subscriptionCycleId`.
- If billing fell behind — for example a subscription was resumed after a long pause — Kasway catches up and issues an invoice for every missed cycle, not just the latest one.
- The invoice behaves like any other merchant invoice: it can be shown on checkout or POS, carries the normal `paymentRequestUri`, and settles through the same KPR-1 verification path as one-time payments.

```mermaid
sequenceDiagram
  participant Merchant as Merchant system
  participant Kasway as Kasway
  participant Customer as Customer

  Merchant->>Kasway: Create plan, customer, subscription
  Kasway-->>Merchant: subscription.created
  loop Every due cycle
    Kasway->>Kasway: Issue cycle invoice
    Kasway-->>Merchant: subscription.invoice.created
    Merchant-->>Customer: Share checkout link or QR
    Customer->>Kasway: Pay through normal KPR-1 checkout
    Kasway-->>Merchant: invoice.paid
  end
```

Merchants own customer communication in this mode. Kasway returns the invoice and checkout identifiers; the merchant decides how to notify the customer or where to display the payment link.

## 4. Mode 2: wallet autopay with the Subscription Pocket

With `wallet_autopay`, the customer activates autopay once from the Kasway mobile wallet and Kasway collects each cycle automatically:

1. The wallet prepares a **payment cell** for the subscription — an on-chain address whose script is derived from the plan's exact payout amounts and billing interval.
2. The customer funds the cell from inside the wallet app.
3. When a cycle falls due, Kasway collects exactly one cycle's amount from the cell and marks the cycle invoice paid. No checkout step is needed.

```mermaid
sequenceDiagram
  participant Customer as Customer wallet
  participant Kasway as Kasway
  participant Merchant as Merchant system

  Customer->>Kasway: Activate autopay (once)
  Kasway-->>Customer: Cell address to fund
  Customer->>Kasway: Fund cell in-app
  loop Every due cycle
    Kasway->>Kasway: Collect one cycle from the cell
    Kasway-->>Merchant: subscription.invoice.paid
  end
```

### Non-custodial by construction

- The cell's on-chain script fixes the exact payout amounts and the minimum time between collections. Kasway can only trigger the scheduled payment — it cannot take more, collect sooner, or send funds anywhere else.
- The customer's keys never leave their wallet. Kasway never holds them.
- The customer can withdraw the entire cell balance at any time, without asking the merchant or Kasway for permission.

### Funding rules

- **Top up any amount — there is no minimum.** The wallet suggests convenient bundles (for example 3, 6, or 12 cycles), but any amount is accepted. A cycle is only collected once the balance covers one full cycle.
- **Top up from inside the wallet app only.** A direct send from an exchange or another wallet to the cell address is **not** counted as subscription balance. Those funds are not lost — they remain the customer's and can be withdrawn — but the subscription will not see them. Always top up in-app.
- **Withdrawing everything does not cancel the subscription.** The subscription stays active; the next due cycle becomes `past_due` and the merchant receives a `subscription.past_due` webhook. Cancelling is a separate, explicit action — by the customer from the wallet, or by the merchant through the API.
- **Past due recovers automatically.** As soon as the customer tops up (or the open cycle invoice is paid through checkout), the cycle is collected and marked paid.

## 5. Cycle statuses

| Status     | Meaning                                                                                                            |
| ---------- | ------------------------------------------------------------------------------------------------------------------ |
| `pending`  | The cycle exists but its invoice has not been issued yet.                                                           |
| `invoiced` | The cycle invoice is issued and payable.                                                                            |
| `paid`     | The cycle settled — through a checkout payment or an automatic Subscription Pocket collection.                      |
| `past_due` | The cycle was due but the Subscription Pocket balance could not cover it. Recovers automatically on top-up or payment. |

For a past-due cycle, the merchant can also issue a replacement invoice with [Retry past due subscription invoice](/en/reference/subscriptions#post-api-commerce-subscriptions-publicid-invoices-retry). A retry re-invoices the same cycle and increments the attempt count; it does not create a new billing period.

## 6. Subscription statuses

| Status      | Meaning                                                                                                            |
| ----------- | -------------------------------------------------------------------------------------------------------------------- |
| `active`    | Kasway bills the next cycle when `nextBillingAt` is due.                                                             |
| `paused`    | Future cycle generation stops until the merchant resumes the subscription.                                           |
| `cancelled` | Billing has ended. No future cycles are generated, and an autopay cell stops collecting.                              |

Pause and cancel affect future billing only; they do not cancel a cycle invoice that is already open. After a cancellation, any remaining Subscription Pocket balance stays withdrawable by the customer.

## 7. Webhooks tell you both invoice and subscription state

These are the subscription-related events Kasway emits:

| Event                          | When it fires                                                                     | Payload                                                              |
| ------------------------------ | --------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| `subscription.created`         | A subscription is created.                                                         | The subscription object.                                              |
| `subscription.paused`          | The merchant pauses the subscription.                                              | The subscription object.                                              |
| `subscription.resumed`         | The merchant resumes the subscription.                                             | The subscription object.                                              |
| `subscription.cancelled`       | The merchant or the customer cancels the subscription.                             | The subscription object.                                              |
| `subscription.invoice.created` | A cycle invoice is issued — including catch-up cycles and merchant retries.        | The invoice object, linked to the subscription and cycle.             |
| `invoice.paid`                 | A cycle invoice is paid through the normal checkout flow.                          | The invoice object plus `settlementTxId`.                             |
| `subscription.invoice.paid`    | A cycle is collected automatically from a Subscription Pocket.                     | The invoice object plus `settlementTxId`.                             |
| `subscription.past_due`        | A due cycle could not be collected because the Pocket balance was insufficient.    | `subscriptionPublicId`, `cyclePublicId`, `invoicePublicId`, `claimTotal`, `activeAmount`. |

Note the split between the two paid events: a checkout payment fires `invoice.paid`, while an automatic Subscription Pocket collection fires `subscription.invoice.paid`. If your system tracks recurring billing state, subscribe to both and treat either as the cycle-paid signal.

## 8. Public checkout endpoints

The Kasway wallet uses a small public surface under `/api/checkout/subscriptions`. The subscription `publicId` acts as the capability; once a cell holds funds, destructive actions additionally require a signature from the customer's wallet key.

| Endpoint                                                       | Purpose                                                                                     |
| -------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| `GET /api/checkout/subscriptions/:publicId`                    | Subscription status: plan summary, billing position, and the autopay cell state (if any).     |
| `POST /api/checkout/subscriptions/:publicId/autopay/prepare`   | Derive the subscription's cell. Body: `{ "refundAddress": "…" }`. Returns the address to fund. |
| `POST /api/checkout/subscriptions/:publicId/autopay`           | Record an in-app funding or top-up transaction. Body: `{ "txId": "…" }`. Repeatable.          |
| `POST /api/checkout/subscriptions/:publicId/cancel`            | Cancel the subscription. Requires the customer's signature once the cell has been funded.     |
| `POST /api/checkout/subscriptions/:publicId/autopay/withdraw/prepare` | Prepare a full-balance withdrawal. Body: `{ "destinationAddress": "…" }`. Returns the digest to sign. |
| `POST /api/checkout/subscriptions/:publicId/autopay/withdraw`  | Submit the signed withdrawal. Body: `{ "signatureHex": "…" }`. Does **not** cancel the subscription. |

For example, the status endpoint returns:

```json
{
  "publicId": "sub_…",
  "status": "active",
  "paymentMode": "wallet_autopay",
  "nextBillingAt": "2026-08-01T00:00:00Z",
  "plan": { "name": "Pro", "amount": "1500000000", "intervalUnit": "month", "intervalCount": 1 },
  "cell": { "state": "active", "covenantAddress": "kaspa:…", "activeAmount": "4500000000", "cyclesRemaining": 3 }
}
```

A full field-level reference for these endpoints will follow in the API reference.

## Current limits

- Fixed-price plans only: no trials, prorations, metered usage, or discounts.
- No hosted subscribe page or customer self-service portal. Merchants share checkout links; customers manage autopay from the Kasway wallet.
- No automatic dunning beyond marking the cycle `past_due`, emitting the webhook, and allowing a merchant retry.

## Related pages

- [KPR-1 Payment Flow](/en/payments/kpr1-payment-flow) for how each generated invoice is paid.
- [Webhooks and Settlement](/en/operations/webhooks-and-settlement) for receiver verification and replay.
- [Errors and Statuses](/en/operations/errors-and-statuses) for payment and checkout state meanings.
- [Subscriptions API](/en/reference/subscriptions) for exact endpoints and schemas.

