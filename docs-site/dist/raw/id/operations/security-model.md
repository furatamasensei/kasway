---
title: "Model Keamanan"
description: "Pahami model kepercayaan non-custodial Kasway, payout yang dimiliki merchant, penandatanganan wallet lokal, dan verifikasi pembayaran yang fail-closed."
canonical_url: "https://docs.kasway.xyz/id/operations/security-model"
---
# Model Keamanan

> Pahami model kepercayaan non-custodial Kasway, payout yang dimiliki merchant, penandatanganan wallet lokal, dan verifikasi pembayaran yang fail-closed.

Kasway bersifat non-custodial. Kasway membantu merchant membuat payment request, membantu wallet memverifikasi apa yang mereka tandatangani, mengamati bukti pembayaran, dan mencatat hasil settlement. Kasway tidak mengambil kendali atas dana pelanggan atau key payout merchant.

Gunakan penjelasan ini ketika Anda perlu memahami batas-batas kepercayaan di balik alur pembayaran.

## Apa yang dikendalikan Kasway

Kasway mengendalikan lapisan koordinasi dan verifikasi:

- Pembuatan invoice dan status checkout publik.
- Instruksi pembayaran KPR-1 yang ditandatangani.
- Pengamatan dan pencocokan pembayaran.
- Catatan settlement dan kredit pembayaran.
- Pembuatan event webhook dan pelacakan delivery.

Kasway menjawab pertanyaan operasional: apakah sebuah invoice telah dibayar, bukti mana yang mendukungnya, apakah sebuah webhook terkirim, dan mengapa sebuah pembayaran berhasil atau gagal di-settle.

## Apa yang tidak dikendalikan Kasway

Kasway tidak:

- Menyimpan private key pelanggan.
- Menyimpan key payout merchant.
- Menandatangani transaksi pelanggan.
- Membelanjakan dari alamat payout merchant.
- Mengonversi request KPR-1 menjadi pembayaran ke alamat biasa.
- Menerima pembayaran yang "mendekati cukup" secara diam-diam.
- Memutuskan sengketa sendirian — arbitrase Tier 2 memerlukan panel M-of-N independen yang secara struktural tidak boleh dimasuki Kasway, dan satu kunci Kasway tidak akan pernah bisa memindahkan dana covenant. Lihat [Penyelesaian Sengketa](https://docs.kasway.xyz/payments/dispute-resolution).

Batasan inilah mengapa penandatanganan wallet tetap lokal dan mengapa pembayaran yang tidak cocok gagal secara fail-closed.

## Memverifikasi tanpa mempercayai Kasway

Dua fakta tentang sebuah pembayaran dapat diperiksa secara independen, tanpa bergantung pada flag tersimpan Kasway:

- **Bukti settlement.** [Endpoint settlement-proof](https://docs.kasway.xyz/payments/kpr1-explorer#bukti-settlement-self-verifying) menghitung ulang canonical hash intent, memverifikasi ulang tanda tangan ed25519-nya terhadap public key penandatangan yang dipublikasikan, dan mengembalikan id transaksi settlement on-chain. Siapa pun dapat mereproduksi pemeriksaan itu dan memastikan covenant membayar output invoice di node Kaspa mana pun.
- **Komitmen konfigurasi.** Setiap signed intent membawa [`configCommitment`](https://docs.kasway.xyz/payments/what-is-kpr1#komitmen-konfigurasi) — hash dari konfigurasi payout/pajak/split/fee merchant. Pelanggan dapat memastikan konfigurasi yang terikat pada pembayaran mereka cocok dengan yang dipublikasikan merchant, sehingga tidak bisa ditukar diam-diam sebelum mint.

## Tanggung jawab merchant

Merchant memiliki alamat payout yang dikonfigurasi pada setup Kasway. Merchant juga menentukan bagaimana sistemnya merespons event webhook.

Merchant sebaiknya:

- Mengonfigurasi alamat payout yang dimiliki merchant.
- Melindungi API key dan secret webhook.
- Memenuhi pesanan dari hasil yang terverifikasi seperti `invoice.paid`.
- Menjaga handler webhook tetap idempoten.

## Tanggung jawab wallet

Wallet melindungi sisi pelanggan dari alur ini.

Wallet sebaiknya:

- Mem-parse `paymentRequestUri` sebagai request KPR-1.
- Mengambil dan memverifikasi intent yang ditandatangani.
- Menampilkan kepada pelanggan jumlah, merchant, jaringan, dan output yang dibutuhkan.
- Menandatangani secara lokal.
- Mengirimkan bukti hanya setelah persetujuan pelanggan.
- Menolak request yang tidak didukung atau tidak dapat diverifikasi.

Sebuah wallet tidak boleh menurunkan request menjadi transfer ke alamat biasa atau menghapus output yang dibutuhkan.

## Verifikasi fail-closed

Kasway menandai invoice sebagai paid hanya setelah pembayaran yang teramati cocok dengan persyaratan invoice.

Pemeriksaan verifikasi mencakup:

- Jaringan dan aset yang diharapkan.
- Jumlah yang diharapkan.
- Bukti transaksi yang diharapkan.
- Template pembayaran atau script hash yang diharapkan.
- Output payout merchant.
- Output fee Kasway.
- Kebijakan konfirmasi.

Underpayment, overpayment, data output yang hilang, jaringan yang salah, intent yang kedaluwarsa, invoice yang dibatalkan, dan alur yang tidak didukung tidak akan secara diam-diam menjadi pembayaran yang berhasil.

## Jaminan praktis

Jaminannya sengaja dibuat sempit: Kasway mengubah status pembayaran hanya ketika ia dapat menghubungkan pembayaran yang teramati dengan invoice yang diterbitkannya dan memverifikasi output yang dibutuhkan.

Hal itu melindungi pelanggan dari menandatangani request yang tidak jelas, melindungi merchant dari memenuhi pesanan atas bukti yang lemah, dan memberikan merchant jejak audit ketika sebuah pembayaran perlu ditinjau.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
