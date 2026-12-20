---
title: "Error dan Status"
description: "Rujukan untuk status checkout, status payment operation, status siklus hidup KPR-1, dan error wallet umum yang menentukan apa yang harus dilakukan setiap tim selanjutnya."
---
# Error dan Status


Kasway menggunakan beberapa lapisan status karena pengguna yang berbeda membutuhkan keputusan yang berbeda. Checkout yang menghadap ke pelanggan butuh bahasa yang sederhana. Operator merchant butuh detail lebih banyak. Sebuah wallet perlu tahu apakah ia dapat melanjutkan dengan aman.

Gunakan halaman ini sebagai rujukan status. Gunakan [Checkout](/id/reference/checkout) dan [Invoices](/id/reference/invoices) untuk field respons yang tepat.

## Status checkout

Status checkout ditujukan untuk layar checkout dan POS yang menghadap ke pelanggan.

| Status               | Arti                                                        | Tindakan yang disarankan                                       |
| -------------------- | ----------------------------------------------------------- | -------------------------------------------------------------- |
| `awaiting_payment`   | Invoice terbuka dan menunggu pembayaran pelanggan.          | Tampilkan QR dari `paymentRequestUri`.                         |
| `confirming_payment` | Kasway memiliki aktivitas pembayaran atau sedang menunggu verifikasi. | Pertahankan penjualan dalam status pending. Jangan otomatis membuat invoice duplikat. |
| `paid`               | Invoice telah terbayar.                                     | Selesaikan penjualan atau tampilkan struk.                    |
| `expired`            | Jendela pembayaran telah ditutup.                           | Berhenti menampilkan QR lama sebagai dapat dibayar.           |
| `cancelled`          | Merchant membatalkan invoice.                               | Hentikan alur pembayaran.                                     |
| `unavailable`        | Kasway tidak dapat memetakan status ke status checkout normal. | Arahkan ke support. Jangan tandai sebagai paid.            |

## Status payment operation

Status payment operation ditujukan untuk operator merchant yang membutuhkan detail lebih banyak daripada yang ditampilkan checkout.

| Status              | Arti                                                                           | Tindakan yang disarankan                                |
| ------------------- | ------------------------------------------------------------------------------ | ------------------------------------------------------- |
| `awaiting_payment`  | Belum ada bukti pembayaran yang memenuhi syarat.                               | Tunggu atau minta pelanggan untuk membayar.            |
| `confirming`        | Bukti pembayaran ada dan verifikasi atau konfirmasi masih berlangsung.         | Pantau timeline. Hindari penagihan duplikat.           |
| `ready_to_settle`   | Verifikasi lolos dan settlement dapat dilanjutkan.                             | Biarkan job settlement atau operator menyelesaikan alur kerja. |
| `paid`              | Invoice telah di-settle sebagai paid.                                          | Lakukan reconciliation, penuhi, atau tutup.            |
| `underpaid`         | Jumlah yang teramati di bawah yang dibutuhkan invoice.                         | Selidiki dan selesaikan melalui operations.            |
| `overpaid`          | Jumlah yang teramati di atas yang dibutuhkan invoice.                          | Selidiki dan catat resolusi yang benar.                |
| `expired`           | Invoice kedaluwarsa sebelum settlement yang valid.                            | Jangan penuhi tanpa keputusan operations yang eksplisit. |
| `cancelled`         | Merchant membatalkan invoice.                                                  | Jangan tagih pembayaran pada invoice lama.             |
| `unapplied_receipt` | Bukti pembayaran ada tetapi tidak dapat diterapkan secara bersih ke invoice.  | Tahan dan selidiki sebelum menerapkan.                 |

## Status siklus hidup KPR-1

Status siklus hidup KPR-1 berguna untuk progres wallet dan visibilitas verifikasi pembayaran.

| Status        | Arti                                                        | Tindakan yang disarankan                                          |
| ------------- | ----------------------------------------------------------- | ----------------------------------------------------------------- |
| `submitted`   | Kasway menerima bukti dari wallet.                          | Anggap hanya sebagai progres. Jangan penuhi.                     |
| `observed`    | Kasway menemukan bukti transaksi kandidat.                  | Tunggu verifikasi.                                                |
| `verified`    | Pembayaran yang teramati cocok dengan persyaratan invoice.  | Tunggu hingga settlement selesai.                                |
| `settled`     | Kasway mencatat kredit pembayaran dan settlement dilanjutkan. | Sistem merchant dapat mengandalkan status invoice paid atau webhook. |
| `failed`      | Pembayaran yang teramati tidak memenuhi aturan invoice.     | Selidiki detail ketidakcocokan.                                  |
| `expired`     | Payment request sudah tidak berlaku.                        | Minta pelanggan menggunakan invoice baru jika pembayaran masih dibutuhkan. |
| `unsupported` | Jalur pembayaran yang dicoba berada di luar alur yang didukung. | Hentikan perilaku fallback yang tidak aman.                  |

## Error wallet umum

Error yang menghadap ke wallet dirancang untuk menghentikan perilaku pembayaran yang tidak aman.

| Error                                  | Arti                                            | Perilaku wallet                                                       |
| -------------------------------------- | ----------------------------------------------- | ---------------------------------------------------------------------- |
| `KPR1_INTENT_NOT_FOUND`                | Intent yang diminta tidak dapat ditemukan.      | Berhenti dan minta pelanggan menyegarkan checkout.                    |
| `KPR1_INVOICE_NOT_OPEN`                | Invoice sudah tidak dapat dibayar.              | Berhenti. Jangan kirim bukti pembayaran baru.                        |
| `KPR1_INTENT_EXPIRED`                  | Intent telah kedaluwarsa.                        | Berhenti dan minta invoice atau payment request baru.                |
| `KPR1_INTENT_NOT_ACCEPTING_PAYMENTS`   | Request tidak menerima pembayaran wallet.        | Berhenti.                                                             |
| `KPR1_PAYMENT_PROOF_REQUIRED`          | Pengiriman tidak menyertakan bukti yang didukung. | Minta wallet menyediakan `txId` atau data transaksi yang ditandatangani. |
| `KPR1_TX_ID_ALREADY_SUBMITTED`         | Sebuah transaction id sudah dikirimkan.         | Jangan ganti dengan transaksi yang berbeda.                          |
| `KPR1_SIGNED_TRANSACTION_RELAY_FAILED` | Relay transaksi yang ditandatangani gagal.      | Laporkan kegagalan dan hindari retry diam-diam yang dapat membingungkan pelanggan. |
| `KPR1_TX_ID_REQUIRED`                  | Pengiriman membutuhkan sebuah transaction id.   | Sertakan transaction id dalam bukti wallet.                          |

## Alasan kegagalan verifikasi

Sebuah transaksi yang teramati masih bisa gagal verifikasi. Alasan umum mencakup:

- Jaringan atau aset salah.
- Transaction id tidak cocok.
- Jumlah tidak cocok.
- Data output lengkap tidak ada.
- Output payout merchant tidak ada.
- Output fee Kasway tidak ada.
- Template pembayaran atau script hash tidak cocok.
- Payment request kedaluwarsa, dibatalkan, dinonaktifkan, atau tidak didukung.

Ini adalah status operasional yang nyata, bukan teks tampilan untuk disembunyikan. Operator harus menggunakan timeline invoice untuk menjelaskan hasilnya.

