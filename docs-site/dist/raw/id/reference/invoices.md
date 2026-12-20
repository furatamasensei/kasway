---
title: "Invoices API"
description: "Endpoint invoice merchant untuk membuat permintaan pembayaran, membaca status invoice, dan membatalkan invoice."
canonical_url: "https://docs.kasway.xyz/id/reference/invoices"
---
# Invoices API

> Endpoint invoice merchant untuk membuat permintaan pembayaran, membaca status invoice, dan membatalkan invoice.

Halaman ini berisi kontrak API persis untuk endpoint Invoices. Setiap bagian endpoint mencakup field request, header, contoh, dan skema response.

Pembuatan invoice menerima field opsional `feeDelegation`. Kosongkan atau gunakan `merchant_subsidized` untuk mempertahankan perilaku default di mana pelanggan membayar jumlah yang diminta dan merchant menanggung fee platform Kasway. Gunakan `customer_pays` untuk menambahkan fee platform sebagai `serviceFeeAmount`; pada mode ini, checkout sebaiknya menampilkan `subtotalAmount`, `serviceFeeAmount`, dan `totalAmount`.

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
