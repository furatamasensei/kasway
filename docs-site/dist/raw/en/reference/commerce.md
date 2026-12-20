---
title: "Commerce API"
description: "Commerce-facing invoice endpoints for creating public invoices and reading customer-safe invoice state."
canonical_url: "https://docs.kasway.xyz/en/reference/commerce"
---
# Commerce API

> Commerce-facing invoice endpoints for creating public invoices and reading customer-safe invoice state.

This page contains the exact API contract for the Commerce endpoints. Each endpoint section includes request fields, headers, examples, and response schemas.

Commerce invoice creation uses the same fee delegation behavior as merchant invoice creation. Omit `feeDelegation` or use `merchant_subsidized` for the default merchant-subsidized fee model. Use `customer_pays` when the customer should see and pay the Kasway platform fee as `serviceFeeAmount` on top of `subtotalAmount`.

[](undefined)

## Create commerce invoice

<api-operation operation-id="post-api-commerce-invoices">



</api-operation>

[](undefined)

## Get commerce invoice

<api-operation operation-id="get-api-commerce-invoices-publicid">



</api-operation>


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
