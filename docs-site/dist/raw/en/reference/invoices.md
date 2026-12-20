---
title: "Invoices API"
description: "Merchant invoice endpoints for creating payment requests, reading invoice state, and cancelling invoices."
canonical_url: "https://docs.kasway.xyz/en/reference/invoices"
---
# Invoices API

> Merchant invoice endpoints for creating payment requests, reading invoice state, and cancelling invoices.

This page contains the exact API contract for the Invoices endpoints. Each endpoint section includes request fields, headers, examples, and response schemas.

Invoice creation accepts an optional `feeDelegation` field. Omit it or use `merchant_subsidized` to keep the default behavior where the customer pays the requested amount and the merchant absorbs the Kasway platform fee. Use `customer_pays` to add the platform fee as `serviceFeeAmount`; in that mode, checkout should display `subtotalAmount`, `serviceFeeAmount`, and `totalAmount`.

[](undefined)

## List invoices

<api-operation operation-id="get-api-invoices">



</api-operation>

[](undefined)

## Create invoice

<api-operation operation-id="post-api-invoices">



</api-operation>

[](undefined)

## Get invoice

<api-operation operation-id="get-api-invoices-id">



</api-operation>

[](undefined)

## Cancel invoice

<api-operation operation-id="post-api-invoices-id-cancel">



</api-operation>


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
