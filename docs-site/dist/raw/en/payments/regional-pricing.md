---
title: "Regional Pricing"
description: "Configure store-scoped sellable countries and exact-country inventory prices without FX, tax, shipping, or compliance assumptions."
canonical_url: "https://docs.kasway.xyz/en/payments/regional-pricing"
---
# Regional Pricing

> Configure store-scoped sellable countries and exact-country inventory prices without FX, tax, shipping, or compliance assumptions.

Regional pricing lets a merchant sell the same inventory item at different atomic KAS prices depending on the customer-selected country.

It is intentionally narrow: Kasway resolves prices from merchant configuration, snapshots the result on the invoice, and does not calculate taxes, shipping, customs duties, legal availability, or FX conversion.

## Source of truth

Use the customer's selected billing or shipping country when creating an invoice:

```json [Regional invoice country]
{
  "storeId": 1,
  "customerCountryCode": "US",
  "items": [{ "inventoryId": 42, "quantity": 1 }]
}
```

Geo-IP may be useful as future advisory UI, but it must not silently override the submitted `customerCountryCode`.

## Configure sellable countries

Regional settings are store-scoped. Use [Get regional pricing settings](https://docs.kasway.xyz/reference/regional-pricing#get-api-regional-pricing-settings) and [Update regional pricing settings](https://docs.kasway.xyz/reference/regional-pricing#put-api-regional-pricing-settings) to choose where a store sells and how missing exact prices behave.

`fallbackPolicy` controls missing exact-country prices:

| Policy | Behavior |
| --- | --- |
| `fail_closed` | Invoice creation fails when no exact regional price exists. |
| `allow_default_price` | Invoice creation may use the inventory default price when no exact regional price exists. |

If a store has a sellable country list, invoice creation fails when `customerCountryCode` is not in that list.

## Configure exact-country prices

Use [List inventory regional prices](https://docs.kasway.xyz/reference/regional-pricing#get-api-inventories-id-regional-prices), [Upsert inventory regional prices](https://docs.kasway.xyz/reference/regional-pricing#put-api-inventories-id-regional-prices), and [Delete inventory regional price](https://docs.kasway.xyz/reference/regional-pricing#delete-api-inventories-id-regional-prices-countrycode) for per-inventory prices.

Regional price amounts are atomic integer strings and are keyed by country and payment asset:

```json [Regional price upsert]
{
  "storeId": 1,
  "prices": [
    { "countryCode": "US", "currency": "KAS", "unitAmount": "120000000" },
    { "countryCode": "CA", "currency": "KAS", "unitAmount": "130000000" }
  ]
}
```

Kasway does not convert currencies. The regional price `currency` must match the invoice `paymentAsset` during resolution.

## Invoice snapshot behavior

For inventory-backed invoice items, do not submit `unitAmount`. Kasway resolves the price server-side and snapshots:

- invoice `pricingCountryCode`
- item `pricingCountryCode`
- item `pricingCurrency`
- item `pricingSource` (`regional_price` or `default_price`)
- item `regionalPriceId` when an exact regional price was used

Later catalog or regional price edits do not mutate historical invoices or public checkout reads.

Manual invoice items still use explicit `name`, `quantity`, and `unitAmount`; they do not receive regional pricing snapshots.

## Limitations

Regional pricing is not tax advice, shipping calculation, customs handling, legal availability enforcement, or compliance screening. Merchants remain responsible for deciding where they can sell and which taxes or duties apply.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
