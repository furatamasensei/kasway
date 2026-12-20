---
title: "Pembayaran"
description: "Pelajari cara kerja payment request Kasway, perilaku POS, konformitas wallet, dan pengujian TN10 mulai dari pembuatan QR hingga settlement yang terverifikasi."
---
# Pembayaran


Bagian ini membahas sisi Kasway yang berhadapan dengan pembayaran: bagaimana sebuah payment request dibuat, bagaimana fee dan split pajak dikonfigurasi, bagaimana checkout sebaiknya menampilkan jumlah pembayaran, bagaimana sebuah wallet sebaiknya membayar, dan bagaimana tim dapat menguji perilaku sebelum mengandalkannya di produksi.

## Baca dengan urutan ini

- [KPR-1](/id/payments/what-is-kpr1) menjelaskan KPR-1, covenant, konstruksi pembayaran, finalisasi, dan dana merchant dalam bahasa sederhana.
- [Alur Pembayaran KPR-1](/id/payments/kpr1-payment-flow) menjelaskan lifecycle dan batas kepercayaan.
- [Penyelesaian Sengketa](/id/payments/dispute-resolution) menjelaskan jalur pelepasan dana berlapis: rilis optimistic, penyelesaian damai, dan panel arbiter.
- [Fee Delegation](/id/payments/fee-delegation) menjelaskan fitur pembayaran yang memilih siapa yang menanggung fee platform.
- [Tax Splits](/id/payments/tax-splits) menjelaskan output pajak tingkat akun opsional untuk pembayaran KPR-1.
- [Integrasi POS](/id/payments/pos-integration) memberikan langkah implementasi checkout dan kasir.
- [Konformitas Wallet](/id/payments/wallet-conformance) mendefinisikan perilaku verifikasi dan submission di sisi wallet.
- [Pengujian TN10](/id/payments/sandbox-testing) menunjukkan cara menjalankan state pembayaran KPR-1 di TN10 dengan fixture dan mock.
- [Langganan Berulang](/id/payments/recurring-subscriptions) menjelaskan penagihan berulang dengan siklus tetap yang dibangun di atas invoice.
- [Langganan Multi-Store](/id/payments/multi-store-subscriptions) menjelaskan identitas store, store tambahan, dan keamanan setup clone/copy/sync.
- [Harga Regional](/id/payments/regional-pricing) menjelaskan negara yang dapat dijual berlingkup store, harga inventaris per-negara yang tepat, fallback eksplisit, dan snapshot invoice.

## Gunakan referensi untuk kontrak

Halaman dalam bagian ini menjelaskan workflow dan perilaku. Gunakan [Invoices](/id/reference/invoices), [Regional Pricing](/id/reference/regional-pricing), [Checkout](/id/reference/checkout), [Commerce](/id/reference/commerce), [Stores](/id/reference/stores), dan [Subscriptions](/id/reference/subscriptions) untuk request body dan skema response yang tepat.

