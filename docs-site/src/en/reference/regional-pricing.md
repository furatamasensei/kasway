---
title: "Regional Pricing"
description: "Store-scoped sellable country settings and exact-country inventory price endpoints with explicit fallback behavior."
---
# Regional Pricing


This page contains the exact API contract for the Regional Pricing endpoints. Each endpoint section includes request fields, headers, examples, and response schemas.

Regional pricing uses the customer-selected country at invoice creation. It supports exact-country inventory prices and explicit default-price fallback only; it does not perform FX conversion, tax calculation, shipping, customs, legal availability checks, or Geo-IP overrides.

<a id="get-api-regional-pricing-countries"></a>

## List supported regional pricing countries

<ApiOperation operation-id="get-api-regional-pricing-countries"></ApiOperation>

<a id="get-api-regional-pricing-settings"></a>

## Get store regional pricing settings

<ApiOperation operation-id="get-api-regional-pricing-settings"></ApiOperation>

<a id="put-api-regional-pricing-settings"></a>

## Update store regional pricing settings

<ApiOperation operation-id="put-api-regional-pricing-settings"></ApiOperation>

