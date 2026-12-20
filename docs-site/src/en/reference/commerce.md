---
title: "Commerce"
description: "Commerce-facing invoice endpoints for creating public invoices and reading customer-safe invoice state."
---
# Commerce


This page contains the exact API contract for the Commerce endpoints. Each endpoint section includes request fields, headers, examples, and response schemas.

Commerce invoice creation uses the same fee delegation behavior as merchant invoice creation. Omit `feeDelegation` or use `merchant_subsidized` for the default merchant-subsidized fee model. Use `customer_pays` when the customer should see and pay the Kasway platform fee as `serviceFeeAmount` on top of `subtotalAmount`.

<a id="post-api-commerce-invoices"></a>

## Create commerce invoice

<ApiOperation operation-id="post-api-commerce-invoices"></ApiOperation>

<a id="get-api-commerce-invoices-publicid"></a>

## Get commerce invoice

<ApiOperation operation-id="get-api-commerce-invoices-publicid"></ApiOperation>

