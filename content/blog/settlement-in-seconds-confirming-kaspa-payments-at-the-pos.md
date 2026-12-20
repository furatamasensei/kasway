---
title: "Settlement in seconds: confirming Kaspa payments at the POS"
description: "How the WASM RPC client observes the covenant tx on-chain and credits merchants in real time."
date: 2026-05-28
tag: Engineering
image: images/settlement-in-seconds-confirming-kaspa-payments-at-the-pos.webp
---

A point-of-sale terminal lives or dies by latency. A cashier cannot wait thirty seconds for a payment to clear while a queue builds behind the counter. Kaspa's fast block cadence gives us the raw speed; the challenge was turning that into a confirmation a merchant can trust in the time it takes to hand over a coffee.

We run a Kaspa RPC client compiled to WASM directly in the browser. When a payer broadcasts the covenant transaction, the terminal is already watching the relevant addresses and picks it up the instant it lands in the DAG. No polling our own backend, no waiting on a webhook round-trip.

Confirmation is a function of acceptance, not just inclusion. The client tracks the transaction as it accumulates blue work and surfaces a clear signal the moment it crosses the threshold the merchant has configured. Low-value sales can settle optimistically; high-value ones can wait for deeper finality — the merchant decides.

The result is a checkout that feels instant without lying about it. The merchant sees real on-chain state, rendered in real time, with none of the intermediary infrastructure that usually sits between a payment and its confirmation.
