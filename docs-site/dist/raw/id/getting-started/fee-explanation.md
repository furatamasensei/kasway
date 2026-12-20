---
title: "Platform Fee"
description: "Pahami platform fee Kasway, apa yang dibayarinya, dan bagaimana ia berbeda dari network fee."
canonical_url: "https://docs.kasway.xyz/id/getting-started/fee-explanation"
---
# Platform Fee

> Pahami platform fee Kasway, apa yang dibayarinya, dan bagaimana ia berbeda dari network fee.

Kasway harus transparan tentang bagaimana ia bertahan. Halaman ini menjelaskan platform fee itu sendiri: bagaimana ia dihitung, apa yang dibayarinya, dan bagaimana ia berbeda dari network fee.

<callout color="neutral" icon="i-lucide-info">

Halaman ini menjelaskan model fee Kasway. Ini bukan kontrak harga, nasihat pajak, atau jaminan bahwa setiap program pembayaran di masa depan akan menggunakan fee yang sama.

</callout>

## Model fee

Kasway mengenakan `0.3% + 0.2 KAS` per transaksi.

Komponen persentase didasarkan pada jumlah transaksi. Komponen tetap `0.2 KAS` dikenakan per transaksi.

Sebagai contoh, pada pembayaran `100 KAS`, platform fee Kasway adalah `0.5 KAS`:

| Komponen | Perhitungan | Fee |
| --- | --- | --- |
| Fee persentase | `0.3%` dari `100 KAS` | `0.3 KAS` |
| Fee tetap | Per transaksi | `0.2 KAS` |
| Total platform fee | `0.3 KAS + 0.2 KAS` | `0.5 KAS` |

Poin pentingnya adalah fee harus terlihat dan dapat dipahami. Merchant harus tahu apa yang Kasway kenakan, dan pelanggan tidak boleh dibawa melalui alur pembayaran yang menyembunyikan informasi pembayaran yang material.

## Apa yang dibayar oleh fee

Platform fee mendukung payment processor dan pekerjaan operasional di sekitarnya:

- Memelihara API Kasway dan payment processor.
- Menandatangani dan menyajikan payment intent KPR-1 yang dihadapkan ke wallet.
- Memverifikasi settlement on-chain sebelum invoice dianggap paid.
- Menjalankan pengiriman webhook, settlement covenant, dan penyelesaian sengketa.
- Melanjutkan pengembangan produk, dokumentasi, dukungan, dan infrastruktur.

## Network fee terpisah

Network fee terpisah dari platform fee Kasway. Network fee adalah bagian dari transaksi blockchain yang mendasarinya dan bukan pendapatan Kasway.

Jangan deskripsikan network fee sebagai pendapatan Kasway, dan jangan gabungkan ke dalam service fee Kasway. Wallet dan permukaan checkout harus menjaga pembedaan ini tetap jelas saat menampilkan biaya pembayaran.

## Apa yang dibaca selanjutnya

- [Fee Delegation](https://docs.kasway.xyz/payments/fee-delegation) menjelaskan fitur pembayaran yang menentukan siapa yang menanggung platform fee.
- [Alur Pembayaran KPR-1](https://docs.kasway.xyz/payments/kpr1-payment-flow) menjelaskan siklus hidup pembayaran yang dihadapkan ke wallet dan required outputs.
- [Webhook dan Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) menjelaskan bagaimana hasil paid diverifikasi dan dikirimkan ke sistem merchant.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
