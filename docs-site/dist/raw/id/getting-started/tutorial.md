---
title: "Tutorial"
description: "Selesaikan perjalanan pembayaran Kasway pertama mulai dari setup merchant, pembuatan invoice, tampilan checkout, serah terima ke wallet, hingga settlement yang terverifikasi."
canonical_url: "https://docs.kasway.xyz/id/getting-started/tutorial"
---
# Tutorial

> Selesaikan perjalanan pembayaran Kasway pertama mulai dari setup merchant, pembuatan invoice, tampilan checkout, serah terima ke wallet, hingga settlement yang terverifikasi.

Tutorial ini memandu Anda melalui pembayaran Kasway pertama. Tutorial ini ditulis untuk implementor yang perlu memahami keseluruhan jalur sebelum menghubungkan setiap endpoint ke dalam sebuah aplikasi.

Di akhir tutorial, Anda seharusnya tahu apa yang harus dikonfigurasi, apa yang harus ditampilkan layar checkout, apa yang diverifikasi wallet, dan sinyal mana yang memungkinkan merchant melakukan fulfillment sebuah order.

## Sebelum mulai

Anda membutuhkan:

- Sebuah akun merchant dengan akses ke API Kasway.
- Sebuah alamat payout Kaspa yang dimiliki merchant.
- Cara untuk membuat invoice dari dashboard, POS, atau integrasi commerce.
- Sebuah layar checkout atau POS yang dapat merender kode QR.
- Sebuah wallet yang kompatibel dengan KPR-1 untuk jalur pembayaran pelanggan.

Untuk kontrak request dan response yang presisi, biarkan [Referensi API](https://docs.kasway.xyz/reference) yang dihasilkan tetap terbuka selama mengikuti tutorial ini.

## 1. Konfigurasikan alamat payout merchant

Kasway membutuhkan alamat payout yang dimiliki oleh merchant sebelum invoice dapat menjadi dapat dibayar. Merchant mengontrol alamat ini. Kasway tidak memilikinya dan tidak dapat membelanjakan dari alamat tersebut.

Simpan alamat tersebut bersama setup merchant:

```json [Merchant setup request]
{
  "kaspa": {
    "mainAddress": "kaspatest:merchant-address-0001"
  }
}
```

Gunakan `POST /api/setup` untuk catatan setup pertama atau `PUT /api/setup` untuk memperbarui yang sudah ada.

Lihat [Buat setup merchant](https://docs.kasway.xyz/reference/setup#post-api-setup), [Perbarui setup merchant](https://docs.kasway.xyz/reference/setup#put-api-setup), dan [Ambil setup merchant](https://docs.kasway.xyz/reference/setup#get-api-setup) untuk kontrak yang presisi.

<callout color="neutral" icon="i-lucide-shield-check">

Lakukan ini saat onboarding merchant. Layar checkout tidak seharusnya menentukan ke mana dana merchant dibayarkan.

</callout>

## 2. Buat sebuah invoice

Sebuah invoice adalah permintaan bisnis untuk pembayaran. Invoice berisi jumlah, item, identitas merchant, public checkout id, dan detail pembayaran yang akan digunakan pelanggan.

Dashboard merchant dapat membuat invoice dengan:

```http [Create merchant invoice]
POST /api/invoices
```

Integrasi commerce dapat membuat invoice yang aman bagi pelanggan dengan:

```http [Create commerce invoice]
POST /api/commerce/invoices
```

Lihat [Buat invoice](https://docs.kasway.xyz/reference/invoices#post-api-invoices) dan [Buat commerce invoice](https://docs.kasway.xyz/reference/commerce#post-api-commerce-invoices) untuk field dan contohnya.

Secara default, merchant menyubsidi platform fee Kasway. Dalam mode tersebut, pelanggan membayar jumlah invoice apa adanya dan `serviceFeeAmount` bernilai `0`.

Untuk membebankan platform fee kepada pelanggan, buat invoice dengan `feeDelegation: "customer_pays"`:

```json [Customer-paid service fee]
{
  "feeDelegation": "customer_pays",
  "items": [{ "name": "Order total", "quantity": 1, "unitAmount": "100000000" }]
}
```

Response invoice menyertakan `subtotalAmount`, `serviceFeeAmount`, dan `totalAmount`. Gunakan `subtotalAmount` sebagai jumlah merchant yang diminta, `serviceFeeAmount` sebagai service fee pelanggan yang terlihat, dan `totalAmount` sebagai jumlah yang harus disetujui pelanggan.

Jika merchant menggunakan harga regional untuk item yang didukung inventaris, kumpulkan negara yang dipilih pelanggan sebelum pembuatan invoice dan kirim `customerCountryCode`, misalnya `"US"`. Kasway menyelesaikan harga spesifik per negara di sisi server, secara opsional mundur ke harga inventaris default hanya jika toko mengizinkannya, dan mengambil snapshot negara/sumber yang teresolusi pada invoice. Jangan kirim `unitAmount` untuk item yang didukung inventaris.

## 3. Render QR checkout dari `paymentRequestUri`

Ketika invoice mendukung alur pembayaran Kasway yang aktif, response menyertakan `paymentRequestUri`. Render nilai tersebut sebagai kode QR atau tautan wallet.

Kontrak pembayaran publik adalah URI request tertanda tangan ditambah payment intent KPR-1 yang diambil. Render URI request tersebut, karena URI itu menyertakan instruksi pembayaran tertanda tangan, required outputs, kedaluwarsa, dan jaringan.

Layar checkout juga harus menampilkan:

- Jumlah yang diminta, service fee bila ada, dan total jumlah yang harus dibayar.
- Label merchant atau toko.
- Status kedaluwarsa bila tersedia.
- Status menunggu yang jelas selama pembayaran masih tertunda.

## 4. Polling status checkout publik

Layar checkout atau POS harus melakukan polling pada endpoint invoice checkout publik:

```http [Checkout status request]
GET /api/checkout/invoices/:publicId
```

Lihat [Ambil invoice checkout publik](https://docs.kasway.xyz/reference/checkout#get-api-checkout-invoices-publicid) untuk skema response-nya.

Gunakan `checkoutState` sebagai tampilan utama yang dihadapkan ke pelanggan:

| Status checkout | Apa yang harus dilakukan layar |
| --- | --- |
| `awaiting_payment` | Tampilkan QR dan tunggu pelanggan. |
| `confirming_payment` | Pertahankan penjualan tetap tertunda dan hindari membuat invoice duplikat secara otomatis. |
| `paid` | Selesaikan penjualan atau tampilkan tanda terima. |
| `expired` | Berhenti menampilkan QR lama sebagai dapat dibayar. |
| `cancelled` | Hentikan alur pembayaran karena merchant membatalkan invoice. |
| `unavailable` | Arahkan ke dukungan alih-alih menganggap invoice sebagai paid. |

## 5. Biarkan wallet memverifikasi dan menandatangani secara lokal

Setelah pelanggan memindai QR, wallet mengambil payment intent KPR-1 tertanda tangan:

```http [KPR-1 intent request]
GET /api/checkout/invoices/:publicId/kpr1-intent
```

Wallet memverifikasi request, menunjukkan kepada pelanggan apa yang akan dibayar, dan menandatangani secara lokal. Kasway tidak menerima kunci privat pelanggan dan tidak menandatangani untuk pelanggan.

Wallet kemudian mengirimkan bukti melalui:

```http [Submit wallet payment]
POST /api/checkout/invoices/:publicId/kpr1-payments
```

Lihat [Ambil payment intent KPR-1](https://docs.kasway.xyz/reference/checkout#get-api-checkout-invoices-publicid-kpr1-intent) dan [Kirim transaksi wallet KPR-1](https://docs.kasway.xyz/reference/checkout#post-api-checkout-invoices-publicid-kpr1-payments) untuk skema yang dihadapkan ke wallet secara presisi.

## 6. Lakukan fulfillment hanya setelah settlement terverifikasi

Sebuah transaction id yang dikirim adalah kemajuan, bukan settlement final. Kasway tetap perlu mengamati pembayaran dan memverifikasi bahwa pembayaran tersebut cocok dengan invoice.

Kasway memeriksa jaringan yang diharapkan, aset, jumlah invoice, template pembayaran, output payout merchant, output fee Kasway, dan kebijakan konfirmasi. Ketika pemeriksaan tersebut lolos, Kasway dapat menandai invoice sebagai paid dan mengirim notifikasi webhook.

Gunakan `invoice.paid` atau status checkout paid sebagai sinyal fulfillment normal. Jangan lakukan fulfillment hanya berdasarkan submission wallet, screenshot pelanggan, atau transaction id yang belum terverifikasi.

## Apa yang dibaca selanjutnya

- [Pengungkapan Hukum dan Kepatuhan](https://docs.kasway.xyz/getting-started/legal-disclosure) menjelaskan status GDPR, pembatasan yurisdiksi, dan risiko pembayaran kripto sebelum penggunaan produksi.
- [Model Sumber Kode](https://docs.kasway.xyz/getting-started/source-model) menjelaskan apa yang source-available dan apa yang tetap closed source.
- [Platform Fee](https://docs.kasway.xyz/getting-started/fee-explanation) menjelaskan besaran platform fee Kasway dan apa yang dibayarinya.
- [Fee Delegation](https://docs.kasway.xyz/payments/fee-delegation) menjelaskan fitur pembayaran yang menentukan siapa yang menanggung platform fee.
- [Harga Regional](https://docs.kasway.xyz/payments/regional-pricing) menjelaskan harga berdasarkan negara yang dipilih pelanggan, kebijakan fallback, dan snapshot invoice.
- [Alur Pembayaran KPR-1](https://docs.kasway.xyz/payments/kpr1-payment-flow) menjelaskan siklus hidup dan batas kepercayaan.
- [Integrasi POS](https://docs.kasway.xyz/payments/pos-integration) menunjukkan cara membangun perilaku checkout yang aman bagi kasir.
- [Konformansi Wallet](https://docs.kasway.xyz/payments/wallet-conformance) mencantumkan persyaratan verifikasi wallet.
- [Webhook dan Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) menjelaskan fulfillment dan replay.
- [Referensi API](https://docs.kasway.xyz/reference) berisi kontrak endpoint yang presisi.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
