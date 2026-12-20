---
title: "Why we built the rail on covenants, not custody"
description: "A look at the KPR-1 design and how signed payment intents keep funds non-custodial end to end."
date: 2026-06-12
tag: Protocol
image: images/why-we-built-the-rail-on-covenants-not-custody.webp
---

Custody is the original sin of payments infrastructure. The moment a rail holds funds on behalf of its users, it inherits the obligations of a bank — and the risk profile to match. We wanted none of that. Kasway is built so that funds never leave the people they belong to until the exact moment they should.

KPR-1 expresses a payment as a signed intent: a covenant that commits to who gets paid, how much, and under what conditions. The merchant proves they are owed; the payer proves they consented. Settlement is the chain enforcing a contract both sides already agreed to, not a third party moving money it briefly controlled.

The practical upshot is that there is no pooled balance to lose, freeze, or misappropriate. Every transaction is self-contained and verifiable on-chain. For merchants that means sovereignty over their own revenue; for us it means we never become the single point of failure that custodial rails inevitably are.

This is the foundation the rest of the platform is built on. Everything else — payment links, the POS — is just ergonomics layered over covenants that keep custody where it belongs.
