---
title: "Pengantar"
description: "Pahami apa yang dilayani Kasway, untuk siapa Kasway ditujukan, dan bagaimana fitur pembayaran, settlement, sengketa, dan integrasinya saling melengkapi."
canonical_url: "https://docs.kasway.xyz/id/getting-started/introduction"
---
# Pengantar

> Pahami apa yang dilayani Kasway, untuk siapa Kasway ditujukan, dan bagaimana fitur pembayaran, settlement, sengketa, dan integrasinya saling melengkapi.

Kasway adalah lapisan API di balik sebuah platform pembayaran merchant. Kasway adalah **rel pembayaran Kaspa**: membantu merchant membuat invoice, memandu pelanggan melalui pembayaran, memverifikasi settlement on-chain, menyelesaikan atau menyengketakan dana, dan memberi tahu sistem merchant lewat webhook.

Kasway bukan sekadar API checkout. Tugas utamanya adalah mengubah aktivitas pembayaran menjadi catatan yang dapat ditindaklanjuti oleh bisnis: invoice, status checkout, observasi pembayaran, settlement on-chain, hasil sengketa, dan event webhook.

## Posisi Kasway

Kasway berada di antara sistem commerce merchant dan pembayaran pelanggan berbasis wallet. Kasway tidak menyimpan dana pelanggan maupun kunci payout merchant. Dana settle ke dalam **covenant** on-chain yang hanya ditegakkan oleh jaringan Kaspa. Kasway mengemas payment request, mengoordinasikan serah terima ke wallet, memverifikasi settlement, dan mengembalikan sinyal yang siap dipakai bisnis untuk fulfillment.

```mermaid
sequenceDiagram
  participant User as Customer or user
  participant Merchant as Merchant checkout
  participant Business as Business systems
  participant Kasway as Kasway API
  participant Wallet as User wallet
  participant Network as Payment network

  Business->>Kasway: Configure merchant account, payouts, catalog, and API access
  Merchant->>Kasway: Create invoice for an order
  Kasway-->>Merchant: Return checkout state and paymentRequestUri
  Merchant-->>User: Show wallet-ready payment request
  User->>Wallet: Approve payment locally
  Wallet->>Kasway: Fetch signed KPR-1 payment intent
  Kasway-->>Wallet: Return verifiable amount, expiry, network, and required outputs
  Wallet->>Network: Sign locally and broadcast payment
  Wallet->>Kasway: Submit transaction proof
  Kasway->>Network: Observe and verify settlement on-chain
  Kasway-->>Business: Send paid status and webhooks
  Business-->>Merchant: Fulfill, release, or dispute the order
```

## Apa yang dilayani Kasway

Kasway melayani commerce merchant dan settlement pembayaran. Kasway menghubungkan momen ketika merchant meminta pembayaran dengan hasil on-chain yang menentukan apakah sebuah order dapat dipenuhi, dirilis, direfund, atau disengketakan.

Siklus hidup utamanya adalah:

1. Seorang merchant atau integrasi membuat invoice.
2. Checkout menampilkan payment request yang siap untuk wallet.
3. Pelanggan membayar dari wallet yang kompatibel.
4. Kasway mengamati dan memverifikasi pembayaran on-chain.
5. Pembayaran settle ke dalam covenant dan invoice ditandai paid.
6. Sistem merchant menerima notifikasi webhook.
7. Covenant dirilis, direfund, diselesaikan bersama, atau dieskalasi menjadi sengketa.

## Untuk siapa Kasway ditujukan

Kasway dibangun untuk beberapa peran yang bekerja pada siklus hidup pembayaran yang sama:

| Audiens | Apa yang mereka butuhkan dari Kasway |
| --- | --- |
| Developer merchant | API key, API invoice commerce, pembacaan checkout, event webhook, dan kontrak endpoint yang presisi. |
| Pemilik dan admin merchant | Setup, store, manajemen katalog, invoice, dan visibilitas status pembayaran. |
| Tim POS dan checkout | Payment request yang jelas, status checkout yang aman bagi pelanggan, dan panduan kasir. |
| Tim wallet | Parsing payment request KPR-1, verifikasi payment intent tertanda tangan, signing lokal, dan submission bukti pembayaran yang aman. |
| Operator | Status invoice, replay webhook, serta alur kerja rilis, refund, dan sengketa covenant. |

## Fitur utama

### Setup dan akses merchant

Kasway menyediakan autentikasi merchant, API key, store, dan setup pembayaran merchant. Konfigurasi payout yang dimiliki merchant adalah bagian dari fondasi ini karena checkout tidak seharusnya menentukan ke mana dana merchant dibayarkan.

### Katalog, invoice, dan checkout

Merchant dapat mengelola koleksi, inventaris, media, kategori POS, mata uang, dan pembuatan invoice. Endpoint checkout publik mengekspos status invoice yang aman bagi pelanggan, sementara endpoint commerce memungkinkan integrasi membuat dan membaca invoice tanpa mengekspos data internal.

### Serah terima pembayaran wallet KPR-1

Kasway menggunakan payment request KPR-1 untuk alur pembayaran non-custodial yang aktif. Checkout merender `paymentRequestUri`, wallet mengambil dan memverifikasi payment intent tertanda tangan, pelanggan menandatangani secara lokal, dan Kasway memverifikasi pembayaran yang diamati sebelum menganggap invoice sebagai paid.

### Settlement dan webhook

Kasway mencatat observasi pembayaran dan settlement covenant, lalu memicu event webhook (seperti `invoice.paid`) agar sistem merchant melakukan fulfillment dari hasil yang terverifikasi alih-alih sinyal lemah seperti screenshot atau transaction id yang belum terverifikasi. Pengiriman ditandatangani, di-retry, dan dapat di-replay.

### Sengketa dan escrow

Pembayaran KPR-1 settle ke dalam covenant on-chain yang menahan dana sampai dirilis, direfund, atau diselesaikan. Ketika pembeli dan penjual berselisih, penyelesaian dieskalasi bertingkat — settlement bilateral dan panel arbiter M-of-N — tanpa menjadikan Kasway satu-satunya penengah. Lihat [Penyelesaian Sengketa](https://docs.kasway.xyz/payments/dispute-resolution).

### Penagihan berulang dan harga regional

Kasway mendukung plan subscription, customer, dan invoice berulang, plus harga regional per negara agar merchant dapat menagih jumlah yang tepat per pasar.

## Misi

Misi Kasway adalah menjadikan penerimaan pembayaran Kaspa non-custodial andal secara operasional bagi merchant.

Itu berarti Kasway tidak berupaya menyimpan dana pelanggan atau kunci payout merchant. Sebaliknya, Kasway mengoordinasikan payment request, memverifikasi pembayaran yang diamati on-chain, menyelesaikannya melalui covenant, dan memberikan setiap tim informasi yang cukup untuk membuat keputusan bisnis yang tepat.

## Visi

Visi Kasway adalah infrastruktur pembayaran merchant yang tepercaya, yang menghubungkan checkout, serah terima ke wallet, settlement on-chain, sengketa, dan webhook dalam satu siklus hidup pembayaran yang koheren.

Tujuannya adalah agar merchant tidak hanya mengetahui bahwa seorang pelanggan mencoba membayar, tetapi juga apakah invoice benar-benar dibayar on-chain, ke mana dana yang di-escrow disalurkan, dan sistem hilir mana yang diberi tahu.

## Ke mana selanjutnya

- [Tutorial](https://docs.kasway.xyz/getting-started/tutorial) untuk panduan pembayaran pertama.
- [Alur Pembayaran KPR-1](https://docs.kasway.xyz/payments/kpr1-payment-flow) untuk siklus hidup pembayaran.
- [Penyelesaian Sengketa](https://docs.kasway.xyz/payments/dispute-resolution) untuk rilis escrow dan tingkatan sengketa.
- [Integrasi POS](https://docs.kasway.xyz/payments/pos-integration) untuk perilaku checkout dan kasir.
- [Konformansi Wallet](https://docs.kasway.xyz/payments/wallet-conformance) untuk persyaratan wallet.
- [Webhook dan Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) untuk fulfillment dan notifikasi.
- [Referensi API](https://docs.kasway.xyz/reference) untuk kontrak endpoint yang presisi.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
