---
title: "Invoices"
description: "Merchant invoice endpoints for creating payment requests, reading invoice state, and cancelling invoices."
---
# Invoices


This page contains the exact API contract for the Invoices endpoints. Each endpoint section includes request fields, headers, examples, and response schemas.

Invoice creation accepts an optional `feeDelegation` field. Omit it or use `merchant_subsidized` to keep the default behavior where the customer pays the requested amount and the merchant absorbs the Kasway platform fee. Use `customer_pays` to add the platform fee as `serviceFeeAmount`; in that mode, checkout should display `subtotalAmount`, `serviceFeeAmount`, and `totalAmount`.

<a id="get-api-invoices"></a>

## List invoices

<ApiOperation operation-id="get-api-invoices"></ApiOperation>

<a id="post-api-invoices"></a>

## Create invoice

<ApiOperation operation-id="post-api-invoices"></ApiOperation>

<a id="get-api-invoices-id"></a>

## Get invoice

<ApiOperation operation-id="get-api-invoices-id"></ApiOperation>

<a id="post-api-invoices-id-cancel"></a>

## Cancel invoice

<ApiOperation operation-id="post-api-invoices-id-cancel"></ApiOperation>

