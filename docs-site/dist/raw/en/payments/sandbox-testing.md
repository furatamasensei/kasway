---
title: "TN10 Testing"
description: "Test KPR-1 checkout integrations on TN10 using signed payment intents, wallet submissions, and controlled fixtures."
canonical_url: "https://docs.kasway.xyz/en/payments/sandbox-testing"
---
# TN10 Testing

> Test KPR-1 checkout integrations on TN10 using signed payment intents, wallet submissions, and controlled fixtures.

Test KPR-1 checkout and POS integrations on Testnet 10 (TN10) against the same contract used in production-shaped flows:

1. Create or fetch an invoice.
2. Render the invoice `paymentRequestUri`.
3. Fetch the signed KPR-1 intent from `/api/checkout/invoices/{publicId}/kpr1-intent`.
4. Submit wallet evidence to `/api/checkout/invoices/{publicId}/kpr1-payments`.
5. Read payment status from the public checkout endpoints.

Use TN10 fixtures, wallet conformance cases, and controlled mocks for underpayment, wrong-output, and delayed-finality scenarios.

## Recommended checks

- Valid KPR-1 intent parsing and signature verification.
- Required merchant, fee, and optional tax outputs.
- Amount mismatch and script-hash mismatch fail-closed behavior.
- Wallet transaction submission idempotency.
- Checkout state transitions from awaiting payment to paid or exception states.

See the KPR-1 payment flow and wallet conformance guides for the active test fixtures.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
