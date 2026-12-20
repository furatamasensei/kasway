---
title: "Alur Pembayaran KPR-1"
description: "Pahami bagaimana Kasway mengemas payment request KPR-1, memandu handoff ke wallet, memverifikasi required outputs, dan memajukan settlement."
canonical_url: "https://docs.kasway.xyz/id/payments/kpr1-payment-flow"
---
# Alur Pembayaran KPR-1

> Pahami bagaimana Kasway mengemas payment request KPR-1, memandu handoff ke wallet, memverifikasi required outputs, dan memajukan settlement.

KPR-1 adalah alur payment request yang digunakan Kasway untuk menghubungkan invoice, layar checkout, wallet, dan verifikasi settlement. Ini bukan pembayaran ke alamat biasa. Ini adalah instruksi pembayaran bertanda tangan yang memungkinkan wallet memverifikasi apa yang diminta untuk dibayar pelanggan sebelum menandatanganinya secara lokal.

Gunakan halaman ini ketika Anda perlu memahami siklus hidupnya. Jika Anda terlebih dahulu membutuhkan penjelasan bahasa sederhana tentang KPR-1 dan covenant, baca [KPR-1](https://docs.kasway.xyz/payments/what-is-kpr1). Gunakan [referensi Checkout API](https://docs.kasway.xyz/reference/checkout) untuk field yang persis, dan gunakan [KPR-1 Explorer APIs](https://docs.kasway.xyz/payments/kpr1-explorer) untuk memeriksa fakta pembayaran publik setelah sebuah request dibuat.

## Siklus hidup sekilas

```mermaid
sequenceDiagram
  participant Merchant as Merchant system
  participant Checkout as Checkout or POS
  participant Wallet as Customer wallet
  participant Kasway as Kasway API
  participant Network as Payment network

  Merchant->>Kasway: Create invoice
  Kasway-->>Merchant: Return invoice and paymentRequestUri
  Merchant-->>Checkout: Show checkout with KPR-1 QR
  Checkout-->>Wallet: Present paymentRequestUri
  Wallet->>Kasway: Fetch signed KPR-1 intent
  Kasway-->>Wallet: Return amount, expiry, network, and required outputs
  Wallet->>Wallet: Verify request and sign locally
  Wallet->>Network: Broadcast signed transaction
  Wallet->>Kasway: Submit txId or signed transaction
  Kasway->>Network: Observe transaction evidence
  Kasway->>Kasway: Verify covenant and required outputs
  Kasway-->>Merchant: Send invoice.paid webhook
```

## 1. Pembuatan invoice mengembalikan sebuah payment request

Merchant membuat invoice dengan [Create invoice](https://docs.kasway.xyz/reference/invoices#post-api-invoices) atau [Create commerce invoice](https://docs.kasway.xyz/reference/commerce#post-api-commerce-invoices). Respons mencakup data invoice yang dihadapkan ke pelanggan dan, ketika alur pembayaran siap, `paymentRequestUri`.

Fee delegation ditentukan saat invoice dibuat. Jika `feeDelegation` dihilangkan atau di-set ke `merchant_subsidized`, pelanggan membayar `subtotalAmount` dan `serviceFeeAmount` bernilai `0`. Jika `feeDelegation` bernilai `customer_pays`, Kasway menambahkan fee platform sebagai `serviceFeeAmount` dan pelanggan membayar `totalAmount`.

Layar checkout sebaiknya meng-encode `paymentRequestUri` sebagai QR code. Layar tidak boleh mengubah pembayaran menjadi QR alamat biasa.

## 2. QR menunjuk ke instruksi pembayaran yang bertanda tangan

Payment request memberi tahu wallet di mana harus mengambil intent yang bertanda tangan dan bagaimana memverifikasinya. Intent yang diambil mendeskripsikan `totalAmount`, jaringan pembayaran, kedaluwarsa, data tampilan merchant, output payout merchant yang diperlukan, output pajak opsional, output split merchant opsional, output fee Kasway yang diperlukan, dan template pembayaran yang diharapkan.

Inilah perbedaan kuncinya:

| Payload | Apa yang diberikannya ke wallet |
| --- | --- |
| Alamat biasa | Hanya tujuan. |
| `paymentRequestUri` | Sebuah payment request yang dapat diverifikasi dengan nominal, kedaluwarsa, jaringan, dan required outputs. |

## 3. Wallet memverifikasi sebelum persetujuan pelanggan

Wallet mengambil intent dari:

```http [KPR-1 intent request]
GET /api/checkout/invoices/:publicId/kpr1-intent
```

Sebelum meminta pelanggan menyetujui, wallet sebaiknya memverifikasi:

- Intent yang diambil cocok dengan request QR.
- Tanda tangan valid.
- Jaringan dan aset cocok dengan konteks wallet.
- Request belum kedaluwarsa.
- Required outputs dapat dipertahankan.
- Transaksi dapat disusun tanpa mengubah payout merchant, pajak opsional, split opsional, atau output fee Kasway.

Lihat [Fetch KPR-1 payment intent](https://docs.kasway.xyz/reference/checkout#get-api-checkout-invoices-publicid-kpr1-intent) untuk skemanya.

## 4. Wallet menandatangani secara lokal

Kasway mengoordinasikan request dan memverifikasi hasilnya, tetapi tidak menandatangani transaksi pelanggan. Wallet memiliki langkah penandatanganan lokal.

Setelah menandatangani, wallet dapat menggunakan salah satu jalur submission yang didukung:

```json [Self-broadcast submission]
{
  "txId": "kpr1_tx_001"
}
```

```json [Signed transaction relay submission]
{
  "txId": "kpr1_tx_002",
  "signedTransaction": {
    "signed": true
  },
  "allowOrphan": false
}
```

Kedua jalur mengirim ke:

```http [Submit KPR-1 payment]
POST /api/checkout/invoices/:publicId/kpr1-payments
```

Self-broadcast berarti wallet mengirim transaksi ke jaringan dan memberi Kasway transaction id-nya. Relay berarti wallet tetap menandatangani secara lokal, lalu memberi Kasway transaksi yang sudah ditandatangani untuk di-relay. Tidak satu pun jalur memberikan key pelanggan ke Kasway.

Kasway Wallet mematuhi batas ini: ia menandatangani secara lokal, hanya mengirimkan `txId` atau objek transaksi yang sudah ditandatangani, dan menyertakan pengujian yang menolak seed phrase, private key, extended key, atau referensi key dalam payload API. Wallet menggunakan Rusty Kaspa WASM SDK yang sesungguhnya untuk penandatanganan dan broadcast; provenance package dan perilaku WebView tetap menjadi bagian dari diligence rilis.

## 5. Kasway memverifikasi pembayaran yang teramati sebelum settlement

Submission wallet tidak sama dengan settlement. Kasway harus mengamati pembayaran dan memverifikasi bahwa ia cocok dengan invoice yang diterbitkannya.

Kasway fails closed ketika kondisi yang diperlukan tidak cocok. Ia tidak diam-diam menerima underpayment, overpayment, output yang hilang, jaringan yang salah, request yang kedaluwarsa, atau pembayaran fallback ke alamat saja.

Verifikasi mencakup:

- Jaringan dan aset yang diharapkan.
- Nominal invoice.
- Transaction id dan data transaksi yang teramati.
- Template pembayaran atau script hash.
- Output payout merchant.
- Output pajak ketika merchant mengaktifkan tax splits.
- Output split ketika merchant mengaktifkan split payments, hingga 5 alamat yang dikonfigurasi.
- Output fee Kasway.
- Kebijakan konfirmasi.

## 6. Settlement menghasilkan sinyal bisnis

Siklus hidup pembayaran dapat mencakup status progres seperti `submitted`, `observed`, dan `verified`. Status ini berguna untuk visibilitas wallet dan operasi, tetapi fulfillment sebaiknya menunggu hasil bisnis.

Untuk sistem merchant, sinyal fulfillment yang normal adalah `invoice.paid`. Layar checkout dapat dianggap selesai ketika `checkoutState` bernilai `paid`.

## Halaman terkait

- [KPR-1](https://docs.kasway.xyz/payments/what-is-kpr1) untuk penjelasan bahasa sederhana tentang KPR-1, covenant, dan settlement merchant.
- [Tax and Split Outputs](https://docs.kasway.xyz/payments/tax-splits) untuk perilaku output pajak dan split opsional.
- [POS Integration](https://docs.kasway.xyz/payments/pos-integration) untuk aturan tampilan checkout.
- [Wallet Conformance](https://docs.kasway.xyz/payments/wallet-conformance) untuk persyaratan implementasi wallet.
- [Errors and Statuses](https://docs.kasway.xyz/operations/errors-and-statuses) untuk makna setiap status.
- [Webhooks and Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) untuk fulfillment dan replay.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
