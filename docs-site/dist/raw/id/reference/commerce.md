---
title: "Commerce API"
description: "Endpoint invoice untuk commerce: membuat invoice publik dan membaca status invoice yang aman bagi pelanggan."
canonical_url: "https://docs.kasway.xyz/id/reference/commerce"
---
# Commerce API

> Endpoint invoice untuk commerce: membuat invoice publik dan membaca status invoice yang aman bagi pelanggan.

Halaman ini berisi kontrak API persis untuk endpoint Commerce. Setiap bagian endpoint mencakup field request, header, contoh, dan skema response.

Pembuatan invoice commerce memakai perilaku fee delegation yang sama dengan pembuatan invoice merchant. Kosongkan `feeDelegation` atau gunakan `merchant_subsidized` untuk model fee default yang ditanggung merchant. Gunakan `customer_pays` jika pelanggan harus melihat dan membayar fee platform Kasway sebagai `serviceFeeAmount` di atas `subtotalAmount`.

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
