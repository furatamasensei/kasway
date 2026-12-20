---
title: "Multi-Store Subscriptions"
description: "Understand store identity, additional stores, and safe setup clone, copy, and sync flows."
canonical_url: "https://docs.kasway.xyz/en/payments/multi-store-subscriptions"
---
# Multi-Store Subscriptions

> Understand store identity, additional stores, and safe setup clone, copy, and sync flows.

Kasway merchants can run more than one store under the same merchant account. A store is an operational unit for setup, checkout identity, catalog/POS records, and webhooks.

This page describes **how multiple stores work under one merchant account** and how to share setup between them safely. It is different from merchant-created customer subscriptions in the [Recurring Subscriptions](https://docs.kasway.xyz/payments/recurring-subscriptions) feature.

## Store identity and `storeId`

Every merchant receives one included default store. Authenticated merchant APIs that accept `storeId` use that store context for reads and writes. If `storeId` is omitted, Kasway resolves the merchant's default store for compatibility.

Use explicit `storeId` for financial, destructive, or operational requests when a merchant has more than one store. This avoids accidentally creating invoices, catalog items, webhook endpoints, or setup changes in the default store.

Public checkout links continue to resolve by invoice `publicId`; customers do not need to know the merchant's internal `storeId`.

## Default and additional stores

Every merchant starts with one default store, and additional stores can be created under the same account. Each store keeps its own setup, catalog/POS records, webhook endpoints, and checkout identity, so one store's configuration changes never leak into another.

## Setup clone, copy, and sync safety

Each store has independent setup by default. Sharing configuration is explicit:

- **Clone** copies all current setup sections from a same-merchant source store to a target store once.
- **Copy** copies only selected sections such as payout, tax, split, redirects, or webhook once.
- **Sync** is an on-demand refresh of selected sections. It is not durable continuous sync.

Source and target stores must belong to the same merchant. Clone/copy/sync do not mutate the source store. Omitted sections stay unchanged on the target, and explicit `false` values are preserved.

## Related reference

- [Stores API](https://docs.kasway.xyz/reference/stores) for store and store setup endpoints.
- [Invoices API](https://docs.kasway.xyz/reference/invoices) for `storeId` invoice creation and filtering.
- [Webhooks API](https://docs.kasway.xyz/reference/webhooks) for store-scoped endpoint and event handling.
- [Subscriptions API](https://docs.kasway.xyz/reference/subscriptions) for store-scoped plans, customers, and subscriptions.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
