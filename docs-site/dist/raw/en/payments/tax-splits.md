---
title: "Tax and Split Outputs"
description: "Configure optional merchant-controlled tax and split outputs for KPR-1 covenant payments."
canonical_url: "https://docs.kasway.xyz/en/payments/tax-splits"
---
# Tax and Split Outputs

> Configure optional merchant-controlled tax and split outputs for KPR-1 covenant payments.

Tax and split outputs let a merchant route part of each KPR-1 payment to configured Kaspa addresses. These are opt-in store setup settings.

Use tax outputs when the merchant already knows the tax percentage they want to collect. Use split outputs when the merchant wants each payment distributed to partners, teams, locations, or other merchant-controlled accounts.

<callout color="warning" icon="i-lucide-triangle-alert">

Kasway does not calculate tax liability or provide tax advice. The merchant controls percentages and destination addresses. Kasway only turns that configuration into required KPR-1 payment outputs.

</callout>

## How it works

When tax and split payments are disabled, KPR-1 payments keep the normal outputs:

- `merchant_net`
- `kasway_fee`

When tax is enabled, Kasway adds a `tax` required output. When split payments are enabled, Kasway adds one `split` required output for each configured split row.

The tax and split amounts are calculated from the invoice `totalAmount` using basis-point integer math. Any rounding remainder stays in `merchant_net`.

```mermaid
sequenceDiagram
  participant Merchant
  participant Kasway
  participant Wallet
  participant Network

  Merchant->>Kasway: Save tax and split settings
  Merchant->>Kasway: Create invoice
  Kasway->>Kasway: Calculate merchant_net, tax, split, and kasway_fee outputs
  Kasway-->>Wallet: Signed KPR-1 intent with required outputs
  Wallet->>Wallet: Verify outputs before signing
  Wallet->>Network: Broadcast transaction with all required outputs
  Kasway->>Network: Observe transaction
  Kasway->>Kasway: Settle only if every required output matches
```

## Enable a tax output

Update merchant setup with `kaspa.taxEnabled`, `kaspa.taxAddress`, and `kaspa.taxPercentage`.

```http [Update merchant setup]
PUT /api/setup
```

```json [Enable tax output]
{
  "kaspa": {
    "mainAddress": "kaspa:merchantaddress",
    "taxEnabled": true,
    "taxAddress": "kaspa:taxaddress",
    "taxPercentage": 7.5
  }
}
```

`taxAddress` is required only when `taxEnabled` is `true`. `taxPercentage` must be greater than `0`, supports at most two decimal places, and must leave room for split outputs and the Kasway platform fee so the merchant-net output remains positive.

## Enable split outputs

Set `kaspa.splitEnabled` and provide up to 5 `splitAddresses` rows.

```json [Enable split outputs]
{
  "kaspa": {
    "mainAddress": "kaspa:merchantaddress",
    "splitEnabled": true,
    "splitAddresses": [
      {
        "identifier": "partner-a",
        "address": "kaspa:partneraddressa",
        "percentage": 15
      },
      {
        "identifier": "partner-b",
        "address": "kaspa:partneraddressb",
        "percentage": 10
      }
    ]
  }
}
```

Split constraints:

- Maximum 5 split addresses.
- Every row must define `identifier`, `address`, and `percentage`.
- Every `address` must be a valid Kaspa address.
- Every `percentage` must be greater than `0` and support at most two decimal places.
- The sum of split percentages must be `100` or less.

Any remaining balance after tax, split outputs, and Kasway fees is sent to the merchant `merchant_net` output.

See [Setup](https://docs.kasway.xyz/reference/setup) and [Stores](https://docs.kasway.xyz/reference/stores) for the exact request and response schemas.

## Checkout and wallet behavior

Invoices and checkout responses expose configured outputs in `requiredOutputs`. Split outputs include the merchant-defined `identifier` and `percentage`.

```json [Required outputs example]
{
  "requiredOutputs": [
    { "role": "merchant_net", "address": "kaspa:merchantaddress", "amountSompi": "74500000" },
    { "role": "tax", "address": "kaspa:taxaddress", "amountSompi": "7500000" },
    {
      "role": "split",
      "identifier": "partner-a",
      "percentage": 15,
      "address": "kaspa:partneraddressa",
      "amountSompi": "15000000"
    },
    { "role": "kasway_fee", "address": "kaspa:feeaddress", "amountSompi": "3000000" }
  ]
}
```

Wallets must preserve every required output exactly. If an observed transaction omits an output, changes an address, or changes an amount, Kasway does not settle the invoice.

## Disable tax or split outputs

Set `taxEnabled` or `splitEnabled` to `false`. Kasway clears the stored tax or split configuration for the Kaspa setup.

Future KPR-1 payment intents will no longer include the disabled output type. Existing signed intents keep the outputs they were created with.

## Operational notes

- Tax and split settings affect new KPR-1 intents only.
- Very small invoices can be rejected when a configured output would round to `0` sompi.
- Split and tax percentages are independent from fee delegation. Fee delegation controls who pays the Kasway platform fee.

## What to read next

- [Fee Delegation](https://docs.kasway.xyz/payments/fee-delegation) explains who pays the Kasway platform fee.
- [KPR-1 Payment Flow](https://docs.kasway.xyz/payments/kpr1-payment-flow) explains required output verification.
- [Wallet Conformance](https://docs.kasway.xyz/payments/wallet-conformance) explains wallet-side checks.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
