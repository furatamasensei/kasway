---
title: "Troubleshooting Payments & Webhooks"
description: "A runbook for the common ways a Kasway payment or webhook goes wrong — invoice stuck pending, invalid signature, webhook failing, expired intent, payment not detected — and how to resolve each."
canonical_url: "https://docs.kasway.xyz/en/operations/troubleshooting-payments-webhooks"
---
# Troubleshooting Payments & Webhooks

> A runbook for the common ways a Kasway payment or webhook goes wrong — invoice stuck pending, invalid signature, webhook failing, expired intent, payment not detected — and how to resolve each.

A practical runbook. For exact state definitions see
[Errors and Statuses](https://docs.kasway.xyz/operations/errors-and-statuses); for retry/rate-limit
behaviour see [Idempotency, Rate Limits & Retries](https://docs.kasway.xyz/payments/idempotency-rate-limits-retries).

## Invoice stuck on `pending` / `awaiting_payment`

The customer says they paid but the invoice never moves.

1. Check the invoice's `paymentStatus.totals` — is `observed` still `0`? Then
 nothing was seen on-chain for the payment address yet.
2. Confirm the payment actually landed on the **invoice's** `paymentAddress` and
 on the **right network** (a TN10 payment to a mainnet invoice never matches).
3. If `observed > 0` but the state is `confirming`, it's waiting for
 confirmations (`paymentStatus.finality.confirmationsRequired`) — give it time.
4. If `observed` is short of `invoice` total → `underpaid`; the customer must top
 up. If over → `overpaid`, handle the surplus per your policy.
5. Still nothing after the funds clearly settled on the correct address/network →
 see "payment not detected" below.

## Payment not detected by the observer

The chain shows a paid transaction, but Kasway never credited it.

- Wrong address or network is the most common cause — re-check both against the
invoice.
- The payment must satisfy the KPR-1 **required outputs** (amount + recipients).
A plain single-output send to the merchant address is **not** a KPR-1 payment
and won't match — pay via a KPR-1-aware wallet, not a manual address send.

## `signature_invalid` on a KPR-1 request

A wallet rejects the request with a signature error.

- Make sure the wallet is verifying against the **correct trusted issuer key**
for the network. An empty/mismatched trusted-key set reports the request as
unverifiable, not as valid.
- Verify the request was not modified in transit — the signature covers the
canonical unsigned intent; any field change invalidates it.

## Intent expired

The request fails with `expired`.

- KPR-1 intents carry an `expiresAt`; the wallet rejects an expired one. This is
by design — **issue a fresh invoice/intent** rather than reusing the old URI.
- If intents expire *too* fast for your flow, lengthen the invoice expiry when
you create it.

## Webhook keeps failing

Deliveries never reach `succeeded`.

1. Your endpoint must return a **`2xx`**. A `3xx` redirect is treated as a
 failure and never followed — point the endpoint at its final HTTPS URL.
2. The URL must be public HTTPS that does **not** resolve to a private/loopback
 address (the outbound SSRF policy refuses those, and re-checks at delivery
 time).
3. Respond **fast** (the delivery has a request timeout). Do heavy work async:
 verify the signature, enqueue, return `200`.
4. Compute the signature HMAC over the **raw** request body — a
 `signature_mismatch` usually means you hashed a re-serialized body.
5. After the max attempts for the profile (balanced = 5), the delivery is marked
 failed. Inspect the delivery's stored response status/body to see what your
 endpoint returned.

## When to escalate

If an invoice settled correctly on-chain, on the right address and network, with
KPR-1 required outputs satisfied, and still isn't credited after confirmations,
capture the invoice `publicId` + the on-chain `txId` and escalate to Kasway —
that's a settlement issue, not a client mistake.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
