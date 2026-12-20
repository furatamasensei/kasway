---
title: "Source Model"
description: "What parts of Kasway are source-available and what that means for merchants, wallets, and integrators."
canonical_url: "https://docs.kasway.xyz/en/getting-started/source-model"
---
# Source Model

> What parts of Kasway are source-available and what that means for merchants, wallets, and integrators.

Kasway V2 is **source-available, not fully open source**.

<callout color="neutral" icon="i-lucide-info">

This page explains Kasway's source-availability model. It is not a license grant or guarantee that every future program will use the same license.

</callout>

Client-facing programs — POS applications, Kiosk applications, examples, and other integration tools — are planned to be open sourced. Wallet-facing payment intents, API contracts, and integration behavior remain documented and inspectable, so merchants, wallets, and developers can always verify what they are integrating with.

The hosted payment processor itself remains closed source. That includes the processing service, operational controls, and the internal systems that run the business side of Kasway payment acceptance.

This does not change the product's non-custodial direction: Kasway does not hold customer funds or merchant payout keys. Funds live in the on-chain covenant, and the trust boundaries that matter to integrators are enforced by the Kaspa network, not by code you cannot see.

## What to read next

- [Platform Fee](https://docs.kasway.xyz/getting-started/fee-explanation) explains Kasway's platform fee amount and what it pays for.
- [Security Model](https://docs.kasway.xyz/operations/security-model) explains Kasway's trust boundaries and non-custodial design.
- [Webhooks and Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) explains how paid outcomes are verified and delivered to merchant systems.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
