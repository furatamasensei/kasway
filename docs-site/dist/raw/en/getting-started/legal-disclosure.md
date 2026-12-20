---
title: "Legal and Compliance Disclosure"
description: "Review Kasway's current GDPR status, jurisdiction limits, and crypto payment risks before using the service in production."
canonical_url: "https://docs.kasway.xyz/en/getting-started/legal-disclosure"
---
# Legal and Compliance Disclosure

> Review Kasway's current GDPR status, jurisdiction limits, and crypto payment risks before using the service in production.

Read this disclosure before using Kasway for live payments. It is written for merchants, developers, operators, and business owners who need to decide whether Kasway can be used in their market and risk environment.

<callout color="warning" icon="i-lucide-scale">

This page is an operational disclosure, not legal advice. Get qualified legal, tax, privacy, and compliance advice before accepting crypto payments in production.

</callout>

## GDPR status

Kasway is not GDPR compliant yet. Do not treat the service as ready for production handling of GDPR-regulated personal data until a formal privacy and legal review is complete.

Before using Kasway with users, merchants, customers, employees, or other data subjects in the EU, EEA, UK, or any other GDPR-aligned jurisdiction, confirm that the required privacy controls are in place for your use case.

At minimum, this review should cover:

- The lawful basis for processing personal data.
- Data processing agreements and subprocessors.
- Data retention, deletion, export, and correction workflows.
- Data subject access request handling.
- Cross-border data transfer requirements.
- Security controls, breach response, and notification obligations.
- Whether payment and webhook records contain personal data.

Until that review is complete, avoid entering personal data into Kasway beyond what is strictly necessary for testing, and do not use Kasway as the system of record for GDPR-regulated production data.

## Jurisdiction restrictions

Crypto payments and virtual asset transactions are prohibited, restricted, licensed, taxed, or regulated differently across jurisdictions. Kasway does not determine whether a merchant, customer, transaction, payment method, asset, wallet, or payout flow is legal in a specific country or region.

Do not use Kasway to offer, accept, facilitate, settle, or advertise crypto payments where your business, customer, transaction, or payment activity is subject to a jurisdiction that prohibits or restricts crypto payments, blockchain payments, virtual asset transfers, or merchant crypto settlement.

Merchants are responsible for determining whether they may legally use Kasway for each market they serve, including requirements for:

- Payment and money transmission licensing.
- Virtual asset service provider obligations.
- Anti-money laundering and counter-terrorist financing controls.
- Sanctions screening and prohibited-party controls.
- Consumer protection, refund, chargeback, and disclosure rules.
- Tax reporting, invoicing, accounting, and record retention.
- Industry-specific restrictions that may apply to the merchant's goods or services.

Kasway API availability, checkout availability, wallet compatibility, or successful technical settlement does not mean the payment is lawful, compliant, taxable correctly, reversible, or appropriate for the merchant's jurisdiction.

## Crypto payment risks

Crypto payment acceptance carries operational, financial, legal, and customer-support risks. Kasway verifies settlement evidence for supported flows, but it does not remove the underlying risk of accepting blockchain-based payments.

Understand these risks before going live:

- Transactions may be irreversible after broadcast or confirmation.
- Network fees, confirmation times, congestion, and finality expectations can change.
- Asset values can move between invoice creation, customer payment, settlement, and reporting.
- Wrong networks, expired requests, unsupported wallets, or modified payment outputs can leave payments unsettled.
- Incorrect merchant payout addresses, lost keys, or compromised wallets can cause permanent loss.
- Refunds, disputes, taxes, accounting treatment, and customer disclosures may require jurisdiction-specific processes.
- Fraud, social engineering, sanctions exposure, and prohibited use cases remain merchant responsibilities.
- Webhooks support operations, but they are not a substitute for legal, tax, accounting, or compliance controls.

## Before production use

Before enabling Kasway for real customers or live funds:

1. Confirm GDPR and privacy readiness for the data you will process.
2. Confirm that crypto payments are allowed for the jurisdictions, products, customers, and payment flows you will support.
3. Define merchant terms, customer disclosures, refund handling, tax treatment, and support playbooks.
4. Review sanctions, AML, licensing, and prohibited-use obligations with qualified counsel.
5. Test the payment flow in a safe environment before accepting production payments.

If any legal, privacy, jurisdictional, custody, tax, or compliance question is unresolved, do not launch live Kasway payment acceptance for that scope.

## What to read next

- [Source Model](https://docs.kasway.xyz/getting-started/source-model) explains what is source-available and what remains closed source.
- [Platform Fee](https://docs.kasway.xyz/getting-started/fee-explanation) explains Kasway's platform fee amount and what it pays for.
- [Fee Delegation](https://docs.kasway.xyz/payments/fee-delegation) explains the payment feature that chooses who carries the platform fee.
- [KPR-1 Payment Flow](https://docs.kasway.xyz/payments/kpr1-payment-flow) explains the payment lifecycle and trust boundaries.
- [Security Model](https://docs.kasway.xyz/operations/security-model) explains what Kasway controls and what it does not control.
- [Webhooks and Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) explains fulfillment and replay behavior.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
