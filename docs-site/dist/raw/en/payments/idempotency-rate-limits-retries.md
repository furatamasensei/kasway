---
title: "Idempotency, Rate Limits & Retries"
description: "How to retry Kasway API calls safely — invoice de-duplication via externalId, the rate-limit headers to honour, and the exact webhook delivery retry policy."
canonical_url: "https://docs.kasway.xyz/en/payments/idempotency-rate-limits-retries"
---
# Idempotency, Rate Limits & Retries

> How to retry Kasway API calls safely — invoice de-duplication via externalId, the rate-limit headers to honour, and the exact webhook delivery retry policy.

Network calls fail and get retried. This page explains how to retry safely
against the Kasway API and what to expect from webhook delivery retries.

## Idempotent invoice creation (via `externalId`)

The API does **not** use an `Idempotency-Key` header today. Instead, invoice
creation is de-duplicated by **`externalId`** — your own stable reference for a
logical invoice (an order id, a cart id, etc.).

- Send a stable `externalId` when you create an invoice.
- If that `externalId` has already been used for your account, the API responds
**`422`** with `External id has already been used` — it will **not** create a
second invoice.
- So on a retry after a timeout, you won't double-charge: either the first call
created the invoice (and the retry 422s), or it didn't (and the retry creates
it).

Because the 422 does not replay the original response, treat it as
"already created": when a retried create returns `422` with that message, fetch
the existing invoice by its `externalId` and continue from there.

> Always set `externalId` from your own durable id, generated **before** the
> first attempt, so every retry carries the same value.

## Rate limits

Rate-limited endpoints return standard headers on every response:

| Header | Meaning |
| --- | --- |
| `X-RateLimit-Limit` | requests allowed in the current window |
| `X-RateLimit-Remaining` | requests left in the window |
| `X-RateLimit-Reset` | Unix epoch **seconds** when the window resets |
| `Retry-After` | (on `429` only) seconds to wait before retrying |

When you receive a **`429 Too Many Requests`**, wait at least `Retry-After`
seconds, then retry with exponential backoff + jitter. Don't retry tighter than
the window — watch `X-RateLimit-Remaining` and slow down before you hit zero.

## Webhook delivery retries

If your endpoint doesn't return a `2xx`, Kasway retries delivery with
**exponential backoff**. There are three retry profiles; **balanced** is the
default:

| Profile | Max attempts | Base delay | Backoff |
| --- | --- | --- | --- |
| Conservative | 3 | 30s | `30s × 2^(n-1)` |
| Balanced (default) | 5 | 60s | `60s × 2^(n-1)` |
| Aggressive | 7 | 15s | `15s × 2^(n-1)` |

So a balanced delivery is attempted at roughly 0s, +60s, +120s, +240s, +480s
before being marked failed after the 5th attempt. A redirect (`3xx`) is treated
as a failure and is never followed — point the endpoint at its final URL.

### Make your handler idempotent

Because a webhook can be delivered more than once (a retry after your `2xx` was
slow, for example), **key your handler on the event id** and ignore an event you
have already processed.

### Verify the signature

Every delivery carries:

- `X-Kasway-Timestamp` — Unix epoch seconds when the payload was signed.
- `X-Kasway-Signature` — `sha256=<hex HMAC>` of `timestamp.rawBody`.

Recompute the HMAC over `timestamp.rawBody`, compare it in constant time, and
reject a timestamp outside a tolerance window (300s is a sensible default) to
stop replays. Reject anything that doesn't verify.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
