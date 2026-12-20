---
title: "Langganan Multi-Store"
description: "Pahami identitas store, store tambahan, dan alur setup clone, copy, dan sync yang aman."
canonical_url: "https://docs.kasway.xyz/id/payments/multi-store-subscriptions"
---
# Langganan Multi-Store

> Pahami identitas store, store tambahan, dan alur setup clone, copy, dan sync yang aman.

Merchant Kasway dapat menjalankan lebih dari satu store di bawah satu akun merchant yang sama. Sebuah store adalah unit operasional untuk setup, identitas checkout, record catalog/POS, dan webhook.

Halaman ini menjelaskan **bagaimana banyak store bekerja di bawah satu akun merchant** dan cara berbagi setup di antara store dengan aman. Ini berbeda dari langganan pelanggan yang dibuat merchant di fitur [Langganan Berulang](https://docs.kasway.xyz/payments/recurring-subscriptions).

## Identitas store dan `storeId`

Setiap merchant menerima satu store default yang sudah termasuk. API merchant terautentikasi yang menerima `storeId` menggunakan konteks store tersebut untuk read dan write. Jika `storeId` dihilangkan, Kasway menyelesaikan store default merchant untuk kompatibilitas.

Gunakan `storeId` eksplisit untuk request finansial, destruktif, atau operasional ketika merchant memiliki lebih dari satu store. Ini menghindari pembuatan invoice, item catalog, webhook endpoint, atau perubahan setup secara tidak sengaja di store default.

Link checkout publik tetap diselesaikan berdasarkan `publicId` invoice; pelanggan tidak perlu mengetahui `storeId` internal merchant.

## Store default dan store tambahan

Setiap merchant memulai dengan satu store default, dan store tambahan dapat dibuat di bawah akun yang sama. Setiap store memiliki setup, record catalog/POS, webhook endpoint, dan identitas checkout-nya sendiri, sehingga perubahan konfigurasi satu store tidak pernah bocor ke store lain.

## Keamanan setup clone, copy, dan sync

Setiap store memiliki setup independen secara default. Berbagi konfigurasi bersifat eksplisit:

- **Clone** menyalin semua bagian setup saat ini dari store sumber satu-merchant ke store target satu kali.
- **Copy** hanya menyalin bagian terpilih seperti payout, pajak, split, redirect, atau webhook satu kali.
- **Sync** adalah refresh on-demand dari bagian terpilih. Ini bukan sync berkelanjutan yang durable.

Store sumber dan target harus milik merchant yang sama. Clone/copy/sync tidak memutasi store sumber. Bagian yang dihilangkan tetap tidak berubah pada target, dan nilai `false` eksplisit dipertahankan.

## Referensi terkait

- [Stores API](https://docs.kasway.xyz/reference/stores) untuk endpoint store dan setup store.
- [Invoices API](https://docs.kasway.xyz/reference/invoices) untuk pembuatan dan filter invoice berdasarkan `storeId`.
- [Webhooks API](https://docs.kasway.xyz/reference/webhooks) untuk penanganan endpoint dan event yang berlingkup store.
- [Subscriptions API](https://docs.kasway.xyz/reference/subscriptions) untuk plan, customer, dan subscription yang berlingkup store.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
