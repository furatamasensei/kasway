---
title: "Pengujian TN10"
description: "Uji integrasi checkout KPR-1 di TN10 menggunakan signed payment intent, submission wallet, dan fixture terkontrol."
canonical_url: "https://docs.kasway.xyz/id/payments/sandbox-testing"
---
# Pengujian TN10

> Uji integrasi checkout KPR-1 di TN10 menggunakan signed payment intent, submission wallet, dan fixture terkontrol.

Uji integrasi checkout dan POS KPR-1 di Testnet 10 (TN10) terhadap kontrak yang sama yang digunakan dalam alur berbentuk produksi:

1. Buat atau ambil sebuah invoice.
2. Render `paymentRequestUri` invoice.
3. Ambil signed KPR-1 intent dari `/api/checkout/invoices/{publicId}/kpr1-intent`.
4. Kirim bukti wallet ke `/api/checkout/invoices/{publicId}/kpr1-payments`.
5. Baca status pembayaran dari endpoint checkout publik.

Gunakan fixture TN10, kasus konformitas wallet, dan mock terkontrol untuk skenario underpayment, output-salah, dan finality tertunda.

## Pemeriksaan yang direkomendasikan

- Parsing KPR-1 intent yang valid dan verifikasi tanda tangan.
- Output merchant wajib, fee, dan pajak opsional.
- Perilaku fail-closed untuk amount mismatch dan script-hash mismatch.
- Idempotensi submission transaksi wallet.
- Transisi state checkout dari menunggu pembayaran ke terbayar atau state exception.

Lihat panduan alur pembayaran KPR-1 dan konformitas wallet untuk fixture pengujian yang aktif.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
