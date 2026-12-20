---
title: "Invoices"
description: "Endpoint invoice merchant untuk membuat permintaan pembayaran, membaca status invoice, dan membatalkan invoice."
---
# Invoices


Halaman ini berisi kontrak API persis untuk endpoint Invoices. Setiap bagian endpoint mencakup field request, header, contoh, dan skema response.

Pembuatan invoice menerima field opsional `feeDelegation`. Kosongkan atau gunakan `merchant_subsidized` untuk mempertahankan perilaku default di mana pelanggan membayar jumlah yang diminta dan merchant menanggung fee platform Kasway. Gunakan `customer_pays` untuk menambahkan fee platform sebagai `serviceFeeAmount`; pada mode ini, checkout sebaiknya menampilkan `subtotalAmount`, `serviceFeeAmount`, dan `totalAmount`.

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

