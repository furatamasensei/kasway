---
title: "Konformitas Wallet"
description: "Terapkan perilaku wallet untuk request KPR-1 Kasway, termasuk parsing QR, verifikasi intent, penandatanganan lokal, submission yang aman, dan pengujian berbasis fixture."
canonical_url: "https://docs.kasway.xyz/id/payments/wallet-conformance"
---
# Konformitas Wallet

> Terapkan perilaku wallet untuk request KPR-1 Kasway, termasuk parsing QR, verifikasi intent, penandatanganan lokal, submission yang aman, dan pengujian berbasis fixture.

Panduan how-to ini ditujukan untuk tim wallet. Panduan ini menjelaskan perilaku minimum yang dibutuhkan sebuah wallet untuk membayar request KPR-1 Kasway dengan aman. Wallet juga dapat menggunakan [KPR-1 Explorer API](https://docs.kasway.xyz/payments/kpr1-explorer) untuk verifikasi publik yang bersifat read-only setelah submission.

Wallet yang kompatibel membaca payment request, memverifikasi signed intent, menampilkan kepada pelanggan apa yang akan dibayar, menandatangani secara lokal, lalu mengirimkan bukti. Wallet harus fail closed ketika tidak dapat mempertahankan request.

## 1. Parse QR sebagai payment request

QR berisi `paymentRequestUri`. Perlakukan sebagai payment request KPR-1, bukan sebagai alamat biasa.

Request menunjuk ke instruksi pembayaran yang dapat dibaca wallet dan menyertakan konteks verifikasi. Wallet yang hanya mendukung pembayaran alamat sebaiknya menolak request dengan jelas alih-alih menurunkannya.

## 2. Ambil signed intent

Ambil intent dari:

```http [KPR-1 intent request]
GET /api/checkout/invoices/:publicId/kpr1-intent
```

Lihat [Ambil KPR-1 payment intent](https://docs.kasway.xyz/reference/checkout#get-api-checkout-invoices-publicid-kpr1-intent) untuk skema response yang tepat.

Intent mendeskripsikan jumlah invoice, network, asset, kedaluwarsa, informasi tampilan merchant, payment template, dan required outputs.

## 3. Verifikasi sebelum meminta persetujuan

Sebelum menampilkan layar persetujuan, verifikasi:

- Intent yang diambil cocok dengan request QR.
- Tanda tangan valid untuk key yang diiklankan.
- Request belum kedaluwarsa.
- Network dan asset cocok dengan konteks wallet.
- Output untuk payout merchant yang wajib, pajak opsional, dan fee Kasway hadir ketika disertakan dalam intent.
- Wallet dapat membangun transaksi tanpa mengubah required outputs.

Jika salah satu pemeriksaan ini gagal, hentikan pembayaran. Jangan mengubah tujuan, menghapus output, mengganti network, atau mengonversi request menjadi transfer alamat biasa.

## 4. Tampilkan kepada pelanggan apa yang akan ditandatangani

Layar persetujuan wallet sebaiknya membuat pembayaran dapat diperiksa. Minimal, tampilkan:

- Nama merchant atau label tampilan.
- Jumlah total.
- Network dan asset pembayaran.
- Output payout merchant.
- Output pajak jika ada.
- Output fee Kasway.
- Status kedaluwarsa atau tidak-lagi-dapat-dibayar bila relevan.

Menyembunyikan required outputs di balik satu baris pembayaran generik membuat pembayaran lebih sulit diverifikasi dan dapat menutupi transaksi yang rusak.

## 5. Tandatangani secara lokal dan kirim bukti

Wallet pelanggan menandatangani secara lokal. Kasway tidak menerima private key pelanggan.

Setelah penandatanganan, kirim salah satu payload yang didukung ke:

```http [Submit KPR-1 wallet payment]
POST /api/checkout/invoices/:publicId/kpr1-payments
```

Untuk wallet yang melakukan broadcast sendiri, kirim transaction id:

```json [Wallet-submitted transaction id]
{
  "txId": "kpr1_tx_001"
}
```

Untuk relay, kirim payload transaksi yang sudah ditandatangani:

```json [Signed transaction relay]
{
  "txId": "kpr1_tx_002",
  "signedTransaction": {
    "signed": true
  },
  "allowOrphan": false
}
```

Lihat [Submit transaksi wallet KPR-1](https://docs.kasway.xyz/reference/checkout#post-api-checkout-invoices-publicid-kpr1-payments) untuk field yang diterima dan response-nya.

## 6. Uji dengan fixture konformitas

Gunakan fixture di [`/fixtures/kpr1-wallet-conformance-v1.json`](https://docs.kasway.xyz/fixtures/kpr1-wallet-conformance-v1.json) untuk menguji perilaku wallet.

Fixture mencakup:

- JSON intent kanonis yang sudah ditandatangani.
- Hash intent yang diharapkan.
- URI QR `kaspa-payment:v1` lengkap.
- Required outputs yang valid.
- Contoh tidak valid untuk output fee yang hilang, jumlah merchant yang salah, script hash yang salah, dan output pajak yang hilang ketika pajak diwajibkan.
- Kasus negatif parser QR untuk scheme yang salah, hash yang hilang, URL request non-HTTPS, network request yang tidak cocok dengan network aktif, dan hint yang kedaluwarsa.
- Contoh verifikasi tanda tangan untuk data valid dan data yang dirusak.
- Ekspektasi tampilan wallet, contoh payload submit yang aman, dan contoh response explorer verifikasi wallet.

Test suite Anda sebaiknya membuktikan perilaku positif maupun negatif: request valid dapat dibayar, dan request yang tidak valid atau tidak didukung berhenti sebelum penandatanganan.

## Baseline mobile wallet

Mobile wallet Kasway dikelola dalam codebase-nya sendiri dan diberi brand **Kasway Wallet**. Ini adalah wallet Ionic Vue + Capacitor dengan network switcher — Testnet 10 (default) dan Mainnet — serta menggunakan Rusty Kaspa WASM SDK asli untuk derivasi key, konstruksi transaksi, penandatanganan, dan broadcast.

Untuk baseline ini:

- Alur scan/import hanya menerima request KPR-1. Alur ini tidak boleh menurunkan ke transfer alamat Kaspa biasa.
- Wallet memverifikasi binding hash, JSON kanonis, metadata tanda tangan Ed25519, network + asset request terhadap network aktif (Testnet 10/TKAS atau Mainnet/KAS), kedaluwarsa, template yang disetujui, script hash, dan required outputs sebelum layar persetujuan.
- Penandatanganan bersifat lokal di wallet. Kasway hanya menerima `txId` atau payload transaksi yang sudah ditandatangani; seed phrase, private key, extended key, dan referensi key tidak boleh diserialisasi ke API Kasway.
- Storage web/dev hanya untuk fixture dan tidak boleh mengaktifkan kustodi nyata.
- Wallet menggunakan Rusty Kaspa WASM SDK asli (tanpa mock).
- Pencarian explorer adalah alat bantu status read-only pasca-submit, bukan otoritas penandatanganan.

## Baseline wallet browser extension

Browser extension Kasway dikelola dalam codebase-nya sendiri dan diberi brand **Kasway Extension Wallet**. Ini adalah wallet Chromium MV3 WXT + Vue + TypeScript. Seperti mobile wallet, ia menawarkan network switcher Testnet 10 (default) + Mainnet dan menggunakan signer Rusty Kaspa WASM asli (aktif secara default). Popup membawa network yang dipilih pada setiap envelope RPC; worker yang terisolasi key menerapkannya (worker tidak memiliki `localStorage`).

Wallet extension memiliki batas keamanan yang berbeda dari native mobile wallet. Baseline extension mensyaratkan:

- Permission manifest minimal: `storage` ditambah host permission Kasway/localhost yang sempit untuk MVP. Jangan meminta `<all_urls>` atau provider permission yang luas.
- Content script hanya mendeteksi payment request KPR-1 eksplisit dari origin yang disetujui dan gesture pengguna. Mereka tidak boleh mengekspos storage, seed, private key, atau API penandatanganan mentah ke halaman.
- Kode background/service-worker memiliki tanggung jawab atas parsing URI, fetch intent, verifikasi, sesi persetujuan, pemeriksaan nonce/replay, akses vault terenkripsi, konstruksi transaksi, orkestrasi penandatanganan, submit yang aman, dan pembacaan status explorer.
- UI popup hanya merender data sesi background yang sudah terverifikasi. Ia harus menampilkan network aktif (Testnet 10 / Mainnet), merchant, total, asset, kedaluwarsa, output net merchant, output pajak opsional, output fee Kasway, dan pemeriksaan verifikasi sebelum persetujuan.
- Skema pesan runtime harus menolak versi/tipe pesan yang tidak dikenal, origin yang tidak terpercaya, gesture pengguna yang hilang, sesi basi, nonce tampilan yang di-replay, dan request raw-sign/provider generik.
- Material seed/private-key tetap terenkripsi di storage extension dan hanya didekripsi di memori yang dikendalikan background saat tidak terkunci. Kunci saat startup, restart service-worker, lock eksplisit, timeout, dan ambang batas kegagalan unlock.
- Tidak ada API provider Kaspa umum, tidak ada fallback alamat biasa, dan tidak ada script merchant arbitrer dalam cakupan. (Wallet memang mengekspos network switcher, tetapi hanya request KPR-1 yang ditandatangani yang dapat dibayar — tidak pernah panggilan provider mentah.)
- Extension menggunakan fixture konformitas dan response verifikasi wallet Explorer yang sama dengan mobile wallet. Bagian fixture khusus extension mendokumentasikan ekspektasi message-boundary, permission, storage, deteksi, dan build.
- Signer Rusty Kaspa WASM asli aktif secara default.

## Checklist wallet

- Parse `paymentRequestUri` sebagai KPR-1.
- Ambil dan verifikasi signed intent.
- Verifikasi hash, tanda tangan, network, asset, kedaluwarsa, dan required outputs, termasuk pajak jika ada.
- Tampilkan detail pembayaran yang dapat dibaca pelanggan sebelum persetujuan.
- Tandatangani secara lokal.
- Kirim `txId` atau transaksi yang sudah ditandatangani.
- Fail closed ketika request tidak dapat diverifikasi atau dibayar dengan aman.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
