---
title: "KPR-1"
description: "A plain-language explanation of Kaspa Payment Request v1, covenant payments, payment construction, network submission, finalization, and merchant settlement."
canonical_url: "https://docs.kasway.xyz/en/payments/what-is-kpr1"
---
# KPR-1

> A plain-language explanation of Kaspa Payment Request v1, covenant payments, payment construction, network submission, finalization, and merchant settlement.

KPR-1 means **Kaspa Payment Request v1**. It is the payment request format Kasway uses for non-custodial covenant payments.

In simpler terms, KPR-1 is a smarter payment instruction than a normal address QR code. A normal QR code usually says: "pay this address." A KPR-1 QR says: "fetch this signed payment request, check the rules, build the exact payment, then ask the customer to approve it."

That extra structure lets Kasway and compatible wallets protect the payment flow without Kasway holding customer or merchant private keys.

<callout color="primary" icon="i-lucide-key-round">

Kasway signs the payment request so wallets can verify it came from Kasway. The customer wallet signs the actual transaction. Kasway does not receive the customer's private keys.

</callout>

The Kasway wallets default to Testnet 10 and include a Mainnet network switcher. They treat KPR-1 QR codes as signed requests, not address fallbacks, and keep transaction signing local to the wallet.

## Why KPR-1 exists

Kasway payments need more information than a single destination address. A payment may need to include:

- The total invoice amount.
- The merchant payout address.
- The Kasway fee output.
- An optional tax output.
- The network and asset.
- An expiry time.
- The approved covenant template and script hash.
- Evidence that the request was signed by Kasway.

If checkout showed only a plain address, an unsupported wallet could accidentally send a payment that skips some required outputs. For example, it might pay only the merchant address and omit the fee output or tax output. KPR-1 prevents that by making the full payment rules part of the wallet flow.

## KPR-1 in one picture

```mermaid
sequenceDiagram
  participant Merchant as Merchant system
  participant Checkout as Checkout or POS
  participant Wallet as Customer wallet
  participant Kasway as Kasway API
  participant Network as Payment network

  Merchant->>Kasway: Create invoice
  Kasway-->>Merchant: Return paymentRequestUri
  Merchant-->>Checkout: Show KPR-1 QR
  Checkout-->>Wallet: Present payment request
  Wallet->>Kasway: Fetch signed KPR-1 intent
  Kasway-->>Wallet: Return rules, outputs, and expiry
  Wallet->>Wallet: Verify request and sign locally
  Wallet->>Network: Broadcast signed transaction
  Wallet->>Kasway: Submit txId or signed payload
  Kasway->>Network: Observe payment evidence
  Kasway->>Kasway: Verify outputs and covenant metadata
  Kasway-->>Merchant: Mark invoice paid and send webhook
```

The important idea is that payment is not considered complete just because a wallet submitted a transaction id. Kasway waits until it can observe and verify the transaction.

## What is a covenant?

A **covenant** is a rule attached to how coins can be spent or routed. You can think of it like payment instructions that the network and verification systems can check.

A normal payment says:

> Send this amount to this address.

A covenant payment can say:

> This payment must follow this approved template, include these exact outputs, and satisfy these conditions.

For Kasway's KPR-1 flow, the covenant is used to support split settlement. That means the payment can require separate outputs such as:

| Output | Plain-language meaning |
| --- | --- |
| `merchant_net` | The amount the merchant should receive. |
| `kasway_fee` | The Kasway platform fee destination. |
| `tax` | Optional merchant-controlled tax destination when tax splits are enabled. |

The customer still approves one payment in the wallet. Behind the scenes, the transaction contains the required outputs instead of sending everything to one address and hoping it is split later.

## What rules does the covenant enforce?

KPR-1 uses an approved covenant template rather than letting each merchant invent custom scripts. The current template is designed for split settlement.

The signed KPR-1 intent tells the wallet and Kasway:

- Which template is allowed.
- Which template version is allowed.
- Which script hash should appear in the payment evidence.
- Which outputs must be present.
- Which addresses and amounts must be used.
- When the payment request expires.

This gives everyone the same checklist. The wallet checks the request before the customer approves it. Kasway checks the observed transaction before the invoice is settled.

## Covenant settlement

Every KPR-1 invoice settles through a **covenant** — there is one settlement model, and it is the same for every invoice. The wallet pays a single output into a P2SH covenant address derived from the approved split-settlement template. Because it is one output to one address, even a basic wallet can fund it. The split into `merchant_net`, `kasway_fee`, and `tax` is then enforced by the network when the covenant is settled, so no party can redirect or skip an output.

<callout color="neutral" icon="i-lucide-scale">

The same covenant also governs **how the funds are released** — normal release, automatic release, refunds, and dispute resolution. The customer can never refund themselves, and dispute outcomes do not depend on a single Kasway key. See [Dispute Resolution](https://docs.kasway.xyz/payments/dispute-resolution).

</callout>

Funds are never held by Kasway. They are held by the covenant, and only the Kaspa network enforces its rules. The signed KPR-1 intent records the covenant terms, so wallets and Kasway agree on how the payment must be built and verified before the customer approves it.

## Configuration commitment

The merchant's rate configuration — payout address, tax, revenue splits, and the platform fee — is captured as a **configuration commitment**: a SHA-256 hash over the normalized config. The commitment is deterministic, so the same configuration always produces the same hash, and it is independent of any single invoice's amounts.

Every signed KPR-1 intent carries this `configCommitment`. Because it rides inside the signed intent, it is covered by the intent's signature and canonical hash and is bound to the covenant the customer funds. A merchant can publish their current commitment (returned on the setup resource), and a customer — or an auditor — can then confirm that the configuration bound to their payment is exactly the one the merchant published, proving it was not swapped between publication and mint.

<callout color="neutral" icon="i-lucide-fingerprint">

The commitment does not reveal the config; it lets anyone **check** a config they already hold against the one that was actually used. The [settlement proof](https://docs.kasway.xyz/payments/kpr1-explorer#settlement-proof-self-verifying) echoes the `configCommitment` alongside the recomputed hash and signature checks.

</callout>

## How a KPR-1 payment is constructed

A KPR-1 payment starts when the merchant creates an invoice.

1. **Kasway calculates the required amounts.**<br>
 Kasway starts with the invoice total. It calculates the merchant-net amount, the Kasway fee, and any optional tax split.
2. **Kasway chooses the allowed covenant template.**<br>
 KPR-1 v1 uses a fixed split-settlement template. This keeps the payment predictable and prevents unreviewed merchant-authored scripts.
3. **Kasway creates the payment intent.**<br>
 The intent is a structured payment instruction. It includes the invoice, amount, expiry, network, required outputs, template metadata, and merchant display details.
4. **Kasway signs the intent.**<br>
 The signature lets a wallet confirm that the instruction has not been changed. If someone tampers with the amount, output address, expiry, or template, verification fails.
5. **Checkout shows a KPR-1 QR code.**<br>
 The QR does not need to contain the whole transaction. It points the wallet to the signed intent and includes a hash so the wallet can confirm it fetched the expected request.

## How the rules are sent to the network

The covenant rules reach the network through the transaction the wallet builds and signs.

The flow is:

1. The wallet reads the signed KPR-1 intent.
2. The wallet checks the signature, expiry, network, amount, and required outputs.
3. The wallet builds a transaction using the approved covenant template.
4. The transaction includes the required outputs and covenant/script metadata.
5. The customer approves and signs in their wallet.
6. The wallet either broadcasts the signed transaction itself or gives Kasway the already-signed transaction to relay.

Kasway may help relay a signed transaction, but it cannot change what the customer signed. If the wallet broadcasts directly, Kasway receives the transaction id. If Kasway relays, it only relays the already-signed payload.

<callout color="success" icon="i-lucide-shield-check">

The wallet is the signer. The network receives a signed transaction. Kasway observes and verifies the result before updating the invoice.

</callout>

## How payments are finalized

KPR-1 has several progress steps. They are not all the same as "paid."

| Step | What it means |
| --- | --- |
| Submitted | The wallet gave Kasway a transaction id or signed transaction. |
| Observed | Kasway found candidate transaction evidence on the network. |
| Verified | The observed transaction matches the signed KPR-1 intent. |
| Settled | Kasway recorded the payment credit and advanced the invoice. |
| Paid | The merchant-facing invoice state is complete. |

Kasway verifies the observed transaction against the signed intent. It checks the expected network, amount, transaction id, covenant/script hash, merchant payout output, optional tax output, Kasway fee output, and confirmation policy.

If something does not match, Kasway fails closed. That means it does not quietly mark the invoice paid. It records the mismatch for operations review instead.

## How merchants receive their funds

KPR-1 is designed so merchant funds go to the merchant's own Kaspa payout address as part of the customer payment transaction.

The merchant does not wait for Kasway to receive funds and manually pay them out later. Instead:

1. The merchant configures a merchant-owned payout address.
2. Kasway includes that address as the required `merchant_net` output in the signed KPR-1 intent.
3. The customer's wallet builds a transaction that pays that output directly.
4. Kasway verifies that the network transaction really includes the correct merchant output.
5. Kasway marks the invoice paid only after verification and settlement policy pass.

The merchant's accounting signal is the paid invoice or webhook, not the early wallet submission event. For integrations, the normal fulfillment signal is `invoice.paid`.

## Why KPR-1 is non-custodial

KPR-1 keeps custody boundaries clear:

- The customer wallet owns customer signing.
- The merchant owns the merchant payout address.
- Kasway signs payment instructions, not customer transactions.
- Kasway verifies transaction evidence before settlement.
- Kasway does not store customer seed phrases or merchant private keys for KPR-1 invoice payments.

This is different from a custodial flow where the payment processor receives funds first and later moves them to the merchant.

## What happens if a wallet does not support KPR-1?

Unsupported wallets should stop clearly instead of trying to pay a fallback address. A plain address payment does not carry the signed intent, covenant template, expiry, or required output rules.

That is why checkout and POS integrations should render the `paymentRequestUri` as the QR code. They should not convert a KPR-1 invoice into a normal address QR.

## What to read next

- [KPR-1 Payment Flow](https://docs.kasway.xyz/payments/kpr1-payment-flow) explains the step-by-step lifecycle.
- [Tax Splits](https://docs.kasway.xyz/payments/tax-splits) explains the optional tax output.
- [Wallet Conformance](https://docs.kasway.xyz/payments/wallet-conformance) explains what compatible wallets must verify.
- [Errors and Statuses](https://docs.kasway.xyz/operations/errors-and-statuses) explains progress and failure states.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
