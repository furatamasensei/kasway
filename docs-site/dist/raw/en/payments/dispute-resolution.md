---
title: "Dispute Resolution"
description: "How Kasway's escrow covenant releases funds through tiered paths — optimistic release, bilateral mutual settlement, and an M-of-N arbiter panel — without making Kasway the sole arbiter."
canonical_url: "https://docs.kasway.xyz/en/payments/dispute-resolution"
---
# Dispute Resolution

> How Kasway's escrow covenant releases funds through tiered paths — optimistic release, bilateral mutual settlement, and an M-of-N arbiter panel — without making Kasway the sole arbiter.

A KPR-1 covenant-mode payment holds funds in an on-chain escrow address until it is clear where the money should go. This page explains **how those funds are released** — on the normal path and when a dispute arises between a customer and a merchant.

The key point: funds are never held by Kasway. They are held by the covenant, and only the Kaspa network enforces its rules. Dispute resolution is **tiered** — it starts as simple as possible and only escalates when it has to.

<callout color="primary" icon="i-lucide-shield-check">

**The most important invariant:** the customer can **never** refund themselves unilaterally. A refund always requires a signature from the merchant or an arbiter. This protects the merchant from a customer who has received the goods and then claims "it never arrived" to request a refund. This rule is enforced by the covenant script, not by Kasway policy.

</callout>

## The starting point for every case

1. **The customer funds the covenant.** The funds are locked on-chain — not yet the merchant's, and not withdrawable by the customer.
2. **The merchant sees the funds locked** and fulfils the order.

The rest is one question: where do the funds go? That determines the tier.

## Tier 0 — Happy path (optimistic)

Most transactions end here.

- **Confirmed release** — the customer approves that the order was received, and the covenant releases the split (`merchant_net`, `kasway_fee`, `tax`) to each destination.
- **Automatic release (capture)** — if the customer goes quiet past a deadline, anyone can trigger a permissionless release to the merchant. This protects the merchant from a customer who received the goods and then disappeared.
- **Voluntary merchant refund** — the merchant can return the full amount to the customer at any time.

No third party is involved at this tier.

## Tier 1 — Mutual settlement (bilateral)

When there is a partial problem (something is short or not exactly as described) and both sides are willing to compromise, they agree on a split of the funds — for example some returned to the customer, the rest to the merchant.

Both parties sign the settlement transaction. Because both sign over the entire output set, the two signatures **are** consent to the exact split. The split is arbitrary, as long as both agree. No arbiter is needed.

## Tier 2 — Arbiter panel (M-of-N)

If the two sides are stuck, the dispute escalates to an **arbiter panel** — for example a threshold of **2 of 3** independent arbiters.

<callout color="neutral" icon="i-lucide-users">

The arbiter panel is **agreed to by both parties at funding time**, and **Kasway's public key is not in it**. Kasway is not the sole judge. Because both parties consented to the panel up front, the panel's decision is one they chose themselves — not Kasway's.

</callout>

The panel reviews the evidence, and a threshold of panel signatures determines the outcome: release to the merchant, or refund to the customer. Each panel member signs independently; Kasway only collects and broadcasts the signatures it is given. The covenant only honours a decision that reaches the M-of-N threshold from the correct panel members — a single Kasway signature can never move the funds.

<callout color="neutral" icon="i-lucide-shield-check">

Kasway operates the settlement mechanics but is **structurally barred from the panel**: in production the platform refuses to start unless an independent arbiter panel is configured, and it rejects any panel that contains Kasway's own key. There is no "Kasway decides alone" path in a live deployment.

</callout>

## Protection at a glance

|  | Customer | Merchant |
| --- | --- | --- |
| **Protected from** | Merchant absconding with funds (locked first, released only when resolved) | False refund claims (customer can't self-refund; auto-release if they go quiet) |
| **Happy path** | Confirm receipt → done | Paid after confirmation or after the deadline |
| **If there's a problem** | Mutual → arbiter; more neutral as it escalates | Same; each level demands evidence, not just a claim |

## What does not change

- **Non-custodial.** Kasway never holds customer funds or merchant payout keys. The funds live in the covenant.
- **Network-enforced.** Every release — a release, a refund, or an arbiter decision — is enforced by the covenant script on Kaspa consensus. No party can redirect an output.
- **Kasway is not the sole judge.** Dispute outcomes do not depend on a single Kasway key. The consented arbiter panel holds that role.

## Next

- [KPR-1](https://docs.kasway.xyz/payments/what-is-kpr1) explains the covenant, split settlement, and merchant funds in plain language.
- [KPR-1 Payment Flow](https://docs.kasway.xyz/payments/kpr1-payment-flow) explains the lifecycle and trust boundaries.
- [Security Model](https://docs.kasway.xyz/operations/security-model) explains Kasway's non-custodial posture.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
