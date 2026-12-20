---
title: "Commerce"
description: "Endpoint invoice untuk commerce: membuat invoice publik dan membaca status invoice yang aman bagi pelanggan."
---
# Commerce


Halaman ini berisi kontrak API persis untuk endpoint Commerce. Setiap bagian endpoint mencakup field request, header, contoh, dan skema response.

Pembuatan invoice commerce memakai perilaku fee delegation yang sama dengan pembuatan invoice merchant. Kosongkan `feeDelegation` atau gunakan `merchant_subsidized` untuk model fee default yang ditanggung merchant. Gunakan `customer_pays` jika pelanggan harus melihat dan membayar fee platform Kasway sebagai `serviceFeeAmount` di atas `subtotalAmount`.

<a id="post-api-commerce-invoices"></a>

## Create commerce invoice

<ApiOperation operation-id="post-api-commerce-invoices"></ApiOperation>

<a id="get-api-commerce-invoices-publicid"></a>

## Get commerce invoice

<ApiOperation operation-id="get-api-commerce-invoices-publicid"></ApiOperation>

