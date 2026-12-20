---
title: "Integrasi POS"
description: "Bangun alur checkout atau POS yang menampilkan payment request Kasway yang benar, melakukan polling status, dan menangani status pending atau exception dengan aman."
---
# Integrasi POS


Panduan how-to ini untuk tim POS dan checkout. Panduan ini mengasumsikan merchant sudah membuat invoice dan layar Anda perlu membantu pelanggan membayarnya.

POS memiliki tugas yang sempit: tampilkan payment request yang benar, jaga kasir tetap terinformasi, dan selesaikan penjualan hanya ketika Kasway menyatakan invoice telah paid.

## 1. Tampilkan QR dari `paymentRequestUri`

Gunakan `paymentRequestUri` yang dikembalikan bersama invoice sebagai payload QR code.

Gunakan `paymentRequestUri` sebagai handoff ke wallet karena ia membawa payment request yang bertanda tangan, hash, kedaluwarsa, jaringan, dan instruksi required output.

Tampilan checkout sebaiknya menampilkan:

- Nominal yang diminta, service fee bila ada, dan total yang harus dibayar.
- Negara/sumber regional pricing ketika invoice mencakup snapshot `pricingCountryCode` atau `pricingSource` item.
- Nama merchant atau store.
- QR code dari `paymentRequestUri`.
- Status checkout saat ini.
- Pesan kedaluwarsa atau pembatalan ketika invoice tidak lagi dapat dibayar.

## 2. Polling status checkout publik

Gunakan endpoint invoice checkout publik untuk memperbarui layar:

```http [Checkout status request]
GET /api/checkout/invoices/:publicId
```

Lihat [Get public checkout invoice](/id/reference/checkout#get-api-checkout-invoices-publicid) untuk payload respons.

Gunakan `checkoutState` untuk pengalaman utama kasir. Field pembayaran yang lebih dalam dapat membantu support atau diagnostik, tetapi tidak boleh membuat POS menebak settlement sendiri.

## 3. Petakan status ke aksi kasir

| `checkoutState`      | Perilaku POS                                                                                       |
| -------------------- | -------------------------------------------------------------------------------------------------- |
| `awaiting_payment`   | Tampilkan QR dan minta pelanggan membayar.                                                         |
| `confirming_payment` | Pertahankan penjualan dalam status pending dan tunggu. Jangan otomatis membuat invoice pengganti.  |
| `paid`               | Selesaikan penjualan dan tampilkan struk.                                                          |
| `expired`            | Hentikan menampilkan QR lama sebagai dapat dibayar. Buat invoice baru hanya jika merchant masih menginginkan pembayaran. |
| `cancelled`          | Hentikan alur pembayaran.                                                                          |
| `unavailable`        | Minta support untuk menyelidiki. Jangan tandai sebagai paid.                                       |

## 4. Tangani kegagalan regional pricing dengan jelas

Saat membuat invoice berbasis inventory untuk store yang menggunakan regional pricing, kumpulkan negara yang dipilih pelanggan dan kirim `customerCountryCode`. Jika Kasway mengembalikan error validasi karena negara tidak didukung atau tidak ada harga di bawah `fail_closed`, hentikan alur pembayaran dan minta pelanggan memilih region yang didukung atau menghubungi merchant.

Jangan menghitung ulang harga di POS setelah invoice dibuat. Pembacaan checkout publik membaca snapshot regional invoice dan item yang dipersistensi.

## 5. Hindari payment request ganda

Ketika sebuah pembayaran berada di `confirming_payment`, pelanggan mungkin sudah bertindak. Membuat invoice baru secara otomatis dapat menyebabkan upaya pembayaran ganda atau kebingungan kasir.

Gunakan jalur support ketika konfirmasi memakan waktu terlalu lama. Saat menghubungi support, sertakan `publicId` invoice, `paymentReference`, dan `txId` apa pun yang terlihat.

## 6. Eskalasi aktivitas pembayaran parsial atau tidak cocok

Sebagian aktivitas pembayaran bukan penjualan yang berhasil. Kasus underpayment, overpayment, pembayaran kedaluwarsa, pembayaran invoice yang dibatalkan, atau required output yang hilang tidak boleh menjadi status sukses POS.

Arahkan kasus-kasus ini ke support merchant agar dapat ditinjau alih-alih diselesaikan sebagai penjualan.

## Checklist POS

- Gunakan `paymentRequestUri` untuk payload QR.
- Polling `GET /api/checkout/invoices/:publicId`.
- Kirim `customerCountryCode` sebelum pembuatan invoice ketika regional pricing dikonfigurasi.
- Perlakukan `paid` sebagai satu-satunya status penyelesaian checkout yang berhasil.
- Hentikan menampilkan QR code lama setelah kedaluwarsa atau pembatalan.
- Jangan membuat invoice ganda saat pembayaran sedang dikonfirmasi.
- Kirim kasus yang macet, underpaid, overpaid, atau struk yang tidak terterapkan ke support.

