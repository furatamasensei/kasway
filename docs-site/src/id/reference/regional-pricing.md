---
title: "Regional Pricing"
description: "Pengaturan negara penjualan per store dan endpoint harga inventaris per negara dengan perilaku fallback eksplisit."
---
# Regional Pricing


Halaman ini berisi kontrak API persis untuk endpoint Regional Pricing. Setiap bagian endpoint mencakup field request, header, contoh, dan skema response.

Regional pricing memakai negara yang dipilih pelanggan saat pembuatan invoice. Mendukung harga inventaris per negara dan fallback harga default eksplisit saja; tidak melakukan konversi FX, perhitungan pajak, pengiriman, bea cukai, pengecekan ketersediaan hukum, atau override Geo-IP.

<a id="get-api-regional-pricing-countries"></a>

## List supported regional pricing countries

<ApiOperation operation-id="get-api-regional-pricing-countries"></ApiOperation>

<a id="get-api-regional-pricing-settings"></a>

## Get store regional pricing settings

<ApiOperation operation-id="get-api-regional-pricing-settings"></ApiOperation>

<a id="put-api-regional-pricing-settings"></a>

## Update store regional pricing settings

<ApiOperation operation-id="put-api-regional-pricing-settings"></ApiOperation>

