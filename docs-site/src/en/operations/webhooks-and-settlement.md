---
title: "Webhooks and Settlement"
description: "Fulfill orders from verified Kasway settlement, verify webhook signatures, and replay failed delivery safely without duplicating business actions."
---
# Webhooks and Settlement


This how-to guide is for developers and operators who connect Kasway payment outcomes to merchant systems.

Kasway separates settlement from notification. Settlement is the verified payment outcome. Webhooks are how Kasway tells merchant systems that the outcome or lifecycle event happened.

## 1. Fulfill from verified outcomes

Do not fulfill an order when a wallet submits proof or when a transaction id first appears. Kasway still needs to observe and verify the payment.

Use `invoice.paid` as the normal fulfillment event. It means the invoice reached the paid business state after Kasway applied the settlement rules.

These are the events Kasway emits today:

| Event                                                                     | Typical use                                                                              |
| ------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `invoice.paid`                                                            | Fulfill the order or mark the sale complete. Fires for one-time invoices and for subscription cycle invoices paid through checkout. |
| `invoice.refunded`                                                        | Reverse fulfillment after a covenant refund settles back to the customer.                 |
| `subscription.created`                                                    | Mirror a new recurring enrollment.                                                        |
| `subscription.paused` / `subscription.resumed` / `subscription.cancelled` | Keep recurring billing state aligned with the merchant system.                            |
| `subscription.invoice.created`                                            | Track a new recurring billing cycle invoice.                                              |
| `subscription.invoice.paid`                                               | Fulfill a recurring cycle collected automatically from a customer's Subscription Pocket.  |
| `subscription.past_due`                                                   | Start merchant follow-up when a due cycle could not be collected.                         |

Endpoint registration also accepts a few additional event names reserved for future use, but only the events above are emitted today.

Use [Recurring Subscriptions](/en/payments/recurring-subscriptions) for the billing lifecycle and [Subscriptions API](/en/reference/subscriptions) for the exact contract.

## 2. Configure webhook endpoints

Manage receivers with webhook endpoint APIs:

- [List webhooks](/en/reference/webhooks#get-api-webhook-endpoints)
- [Create webhook endpoint](/en/reference/webhooks#post-api-webhook-endpoints)
- [Update webhook endpoint](/en/reference/webhooks#put-api-webhook-endpoints-id)
- [Pause webhook endpoint](/en/reference/webhooks#post-api-webhook-endpoints-id-pause)
- [Resume webhook endpoint](/en/reference/webhooks#post-api-webhook-endpoints-id-resume)
- [Rotate webhook endpoint secret](/en/reference/webhooks#post-api-webhook-endpoints-id-rotate-secret)

Use paused endpoints during receiver maintenance. Rotate secrets when credentials may have been exposed or when following an internal key rotation schedule.

## 3. Verify signatures before trusting the payload

Kasway signs webhook deliveries. Your receiver should verify the signature before processing the event.

Use the raw request body when computing the signature. Do not verify against a parsed and re-serialized JSON body, because whitespace or property order changes can invalidate the check.

Webhook deliveries include headers such as:

- `X-Kasway-Event`
- `X-Kasway-Delivery`
- `X-Kasway-Timestamp`
- `X-Kasway-Webhook-Version`
- `X-Kasway-Signature`

Your receiver should also store processed event or delivery ids. Retries and replays are expected operational behavior, so handlers must be idempotent.

## 4. Inspect events and deliveries separately

Kasway stores the event and each delivery attempt separately:

- The event is the fact that happened.
- The delivery is one attempt to send that fact to one endpoint.

Use:

- [List webhook events](/en/reference/webhooks#get-api-webhook-events)
- [Get webhook event](/en/reference/webhooks#get-api-webhook-events-id)
- [List webhook deliveries](/en/reference/webhooks#get-api-webhook-deliveries)
- [Get webhook delivery](/en/reference/webhooks#get-api-webhook-deliveries-id)

This separation helps recovery. A single failed delivery can be replayed without inventing a new payment event.

## 5. Replay safely

Replay at the narrowest useful level:

- Replay a delivery when one endpoint missed one event.
- Replay an event when the stored event should be sent again to active subscribers.

Use [Replay webhook delivery](/en/reference/webhooks#post-api-webhook-deliveries-id-replay) or [Replay webhook event](/en/reference/webhooks#post-api-webhook-events-id-replay).

Your receiver must treat replay as a duplicate-safe operation. If an order was already fulfilled from `invoice.paid`, or a recurring cycle was already recorded from `subscription.invoice.paid`, the replay should confirm the existing state instead of running the business action twice.

## Settlement checklist

- Fulfill from `invoice.paid`, not wallet submission.
- Track `subscription.invoice.created`, `subscription.invoice.paid`, and `subscription.past_due` if you mirror recurring billing state.
- Verify webhook signatures against the raw body.
- Store event or delivery ids for idempotency.
- Inspect events and deliveries separately.
- Replay the smallest failed unit.

