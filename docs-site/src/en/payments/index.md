---
title: "Payments"
description: "Learn how Kasway payment requests, POS behavior, wallet conformance, and TN10 testing work from QR generation through verified settlement."
---
# Payments


This section covers the payment-facing side of Kasway: how a payment request is created, how fees and tax splits are configured, how checkout should present payment amounts, how a wallet should pay, and how teams can test behavior before relying on it in production.

## Read in this order

- [KPR-1](/en/payments/what-is-kpr1) explains KPR-1, covenants, payment construction, finalization, and merchant funds in plain language.
- [KPR-1 Payment Flow](/en/payments/kpr1-payment-flow) explains the lifecycle and trust boundaries.
- [Dispute Resolution](/en/payments/dispute-resolution) explains the tiered fund-release paths: optimistic release, mutual settlement, and an arbiter panel.
- [Fee Delegation](/en/payments/fee-delegation) explains the payment feature that chooses who carries the platform fee.
- [Tax Splits](/en/payments/tax-splits) explains the optional account-level tax output for KPR-1 payments.
- [POS Integration](/en/payments/pos-integration) gives checkout and cashier implementation steps.
- [Wallet Conformance](/en/payments/wallet-conformance) defines wallet-side verification and submission behavior.
- [TN10 Testing](/en/payments/sandbox-testing) shows how to exercise KPR-1 payment states on TN10 with fixtures and mocks.
- [Recurring Subscriptions](/en/payments/recurring-subscriptions) explains fixed-cycle recurring billing built on top of invoices.
- [Multi-Store Subscriptions](/en/payments/multi-store-subscriptions) explains store identity, additional stores, and setup clone/copy/sync safety.
- [Regional Pricing](/en/payments/regional-pricing) explains store-scoped sellable countries, exact-country inventory prices, explicit fallback, and invoice snapshots.

## Use the reference for contracts

The pages in this section explain workflow and behavior. Use [Invoices](/en/reference/invoices), [Regional Pricing](/en/reference/regional-pricing), [Checkout](/en/reference/checkout), [Commerce](/en/reference/commerce), [Stores](/en/reference/stores), and [Subscriptions](/en/reference/subscriptions) for exact request bodies and response schemas.

