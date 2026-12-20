---
title: "Security Model"
description: "Understand Kasway's non-custodial trust model, merchant-owned payouts, local wallet signing, and fail-closed payment verification."
canonical_url: "https://docs.kasway.xyz/en/operations/security-model"
---
# Security Model

> Understand Kasway's non-custodial trust model, merchant-owned payouts, local wallet signing, and fail-closed payment verification.

Kasway is non-custodial. It helps merchants create payment requests, helps wallets verify what they are signing, observes payment evidence, and records settlement outcomes. It does not take control of customer funds or merchant payout keys.

Use this explanation when you need to understand the trust boundaries behind the payment flow.

## What Kasway controls

Kasway controls the coordination and verification layer:

- Invoice creation and public checkout state.
- Signed KPR-1 payment instructions.
- Payment observation and matching.
- Settlement records and payment credits.
- Webhook event creation and delivery tracking.

Kasway answers operational questions: whether an invoice was paid, which evidence supports it, whether a webhook delivered, and why a payment did or did not settle.

## What Kasway does not control

Kasway does not:

- Hold customer private keys.
- Hold merchant payout keys.
- Sign customer transactions.
- Spend from the merchant payout address.
- Convert KPR-1 requests into plain address payments.
- Accept close-enough payments silently.
- Decide a dispute alone — Tier 2 arbitration requires an independent M-of-N panel that Kasway is structurally barred from, and a single Kasway key can never move covenant funds. See [Dispute Resolution](https://docs.kasway.xyz/payments/dispute-resolution).

This boundary is why wallet signing remains local and why mismatched payments fail closed.

## Verifying without trusting Kasway

Two facts about a payment can be checked independently, without relying on Kasway's stored flags:

- **Settlement proof.** The [settlement-proof endpoints](https://docs.kasway.xyz/payments/kpr1-explorer#settlement-proof-self-verifying) recompute the intent's canonical hash, re-verify its ed25519 signature against the published signing key, and return the on-chain settlement transaction id. Anyone can reproduce the checks and confirm the covenant paid the invoice's outputs on any Kaspa node.
- **Configuration commitment.** Every signed intent carries a [`configCommitment`](https://docs.kasway.xyz/payments/what-is-kpr1#configuration-commitment) — a hash of the merchant's payout/tax/split/fee configuration. A customer can confirm the config bound to their payment matches the one the merchant published, so it cannot be quietly swapped before mint.

## Merchant responsibility

The merchant owns the payout address configured in Kasway setup. The merchant also decides how its systems respond to webhook events.

Merchants should:

- Configure a merchant-owned payout address.
- Protect API keys and webhook secrets.
- Fulfill from verified outcomes such as `invoice.paid`.
- Keep webhook handlers idempotent.

## Wallet responsibility

The wallet protects the customer side of the flow.

Wallets should:

- Parse `paymentRequestUri` as a KPR-1 request.
- Fetch and verify the signed intent.
- Show the customer the amount, merchant, network, and required outputs.
- Sign locally.
- Submit proof only after customer approval.
- Refuse unsupported or unverifiable requests.

A wallet should not downgrade the request to a plain address transfer or remove required outputs.

## Fail-closed verification

Kasway marks an invoice paid only after the observed payment matches the invoice requirements.

Verification checks include:

- Expected network and asset.
- Expected amount.
- Expected transaction evidence.
- Expected payment template or script hash.
- Merchant payout output.
- Kasway fee output.
- Confirmation policy.

Underpayment, overpayment, missing output data, wrong network, expired intent, cancelled invoice, and unsupported flows do not silently become successful payments.

## Practical guarantee

The guarantee is intentionally narrow: Kasway changes payment state only when it can connect an observed payment to the invoice it issued and verify the required outputs.

That protects customers from signing unclear requests, protects merchants from fulfilling on weak evidence, and gives merchants an audit trail when a payment needs review.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
