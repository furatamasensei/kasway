---
title: "Pengungkapan Hukum dan Kepatuhan"
description: "Tinjau status GDPR Kasway saat ini, batasan yurisdiksi, dan risiko pembayaran kripto sebelum menggunakan layanan ini di produksi."
canonical_url: "https://docs.kasway.xyz/id/getting-started/legal-disclosure"
---
# Pengungkapan Hukum dan Kepatuhan

> Tinjau status GDPR Kasway saat ini, batasan yurisdiksi, dan risiko pembayaran kripto sebelum menggunakan layanan ini di produksi.

Baca pengungkapan ini sebelum menggunakan Kasway untuk pembayaran live. Pengungkapan ini ditulis untuk merchant, developer, operator, dan pemilik bisnis yang perlu memutuskan apakah Kasway dapat digunakan di pasar dan lingkungan risiko mereka.

<callout color="warning" icon="i-lucide-scale">

Halaman ini adalah pengungkapan operasional, bukan nasihat hukum. Dapatkan nasihat hukum, pajak, privasi, dan kepatuhan yang berkualifikasi sebelum menerima pembayaran kripto di produksi.

</callout>

## Status GDPR

Kasway belum patuh terhadap GDPR. Jangan anggap layanan ini siap untuk penanganan data pribadi yang diatur GDPR di produksi sampai tinjauan privasi dan hukum formal selesai.

Sebelum menggunakan Kasway dengan pengguna, merchant, pelanggan, karyawan, atau subjek data lain di UE, EEA, UK, atau yurisdiksi lain yang selaras dengan GDPR, pastikan bahwa kontrol privasi yang diperlukan telah tersedia untuk kasus penggunaan Anda.

Setidaknya, tinjauan ini harus mencakup:

- Dasar hukum untuk pemrosesan data pribadi.
- Perjanjian pemrosesan data dan subprocessor.
- Alur kerja retensi, penghapusan, ekspor, dan koreksi data.
- Penanganan permintaan akses subjek data.
- Persyaratan transfer data lintas batas.
- Kontrol keamanan, respons pelanggaran, dan kewajiban notifikasi.
- Apakah catatan pembayaran dan webhook mengandung data pribadi.

Sampai tinjauan tersebut selesai, hindari memasukkan data pribadi ke dalam Kasway melebihi apa yang benar-benar diperlukan untuk pengujian, dan jangan gunakan Kasway sebagai sistem pencatatan untuk data produksi yang diatur GDPR.

## Pembatasan yurisdiksi

Pembayaran kripto dan transaksi aset virtual dilarang, dibatasi, dilisensikan, dikenai pajak, atau diatur secara berbeda di berbagai yurisdiksi. Kasway tidak menentukan apakah seorang merchant, pelanggan, transaksi, metode pembayaran, aset, wallet, atau alur payout legal di suatu negara atau wilayah tertentu.

Jangan gunakan Kasway untuk menawarkan, menerima, memfasilitasi, melakukan settlement, atau mengiklankan pembayaran kripto di tempat bisnis, pelanggan, transaksi, atau aktivitas pembayaran Anda tunduk pada yurisdiksi yang melarang atau membatasi pembayaran kripto, pembayaran blockchain, transfer aset virtual, atau settlement kripto merchant.

Merchant bertanggung jawab untuk menentukan apakah mereka boleh secara legal menggunakan Kasway untuk setiap pasar yang mereka layani, termasuk persyaratan untuk:

- Lisensi pembayaran dan pengiriman uang (money transmission).
- Kewajiban penyedia layanan aset virtual.
- Kontrol anti pencucian uang dan kontra pendanaan terorisme.
- Penyaringan sanksi dan kontrol pihak yang dilarang.
- Aturan perlindungan konsumen, pengembalian dana, chargeback, dan pengungkapan.
- Pelaporan pajak, faktur, akuntansi, dan retensi catatan.
- Pembatasan khusus industri yang mungkin berlaku untuk barang atau jasa merchant.

Ketersediaan API Kasway, ketersediaan checkout, kompatibilitas wallet, atau keberhasilan settlement teknis tidak berarti pembayaran tersebut legal, patuh, dikenai pajak dengan benar, dapat dibalik, atau sesuai untuk yurisdiksi merchant.

## Risiko pembayaran kripto

Penerimaan pembayaran kripto membawa risiko operasional, finansial, hukum, dan dukungan pelanggan. Kasway memverifikasi bukti settlement untuk alur yang didukung, tetapi tidak menghilangkan risiko mendasar dalam menerima pembayaran berbasis blockchain.

Pahami risiko-risiko berikut sebelum go live:

- Transaksi mungkin tidak dapat dibalik setelah broadcast atau konfirmasi.
- Network fee, waktu konfirmasi, kepadatan jaringan, dan ekspektasi finalitas dapat berubah.
- Nilai aset dapat bergerak antara pembuatan invoice, pembayaran pelanggan, settlement, dan pelaporan.
- Jaringan yang salah, request yang kedaluwarsa, wallet yang tidak didukung, atau output pembayaran yang dimodifikasi dapat membuat pembayaran tidak ter-settle.
- Alamat payout merchant yang salah, kunci yang hilang, atau wallet yang disusupi dapat menyebabkan kerugian permanen.
- Pengembalian dana, sengketa, pajak, perlakuan akuntansi, dan pengungkapan pelanggan mungkin memerlukan proses khusus yurisdiksi.
- Penipuan, rekayasa sosial, paparan sanksi, dan kasus penggunaan yang dilarang tetap menjadi tanggung jawab merchant.
- Webhook mendukung operasi, tetapi bukan pengganti kontrol hukum, pajak, akuntansi, atau kepatuhan.

## Sebelum penggunaan produksi

Sebelum mengaktifkan Kasway untuk pelanggan nyata atau dana live:

1. Pastikan kesiapan GDPR dan privasi untuk data yang akan Anda proses.
2. Pastikan bahwa pembayaran kripto diizinkan untuk yurisdiksi, produk, pelanggan, dan alur pembayaran yang akan Anda dukung.
3. Tentukan ketentuan merchant, pengungkapan pelanggan, penanganan pengembalian dana, perlakuan pajak, dan playbook dukungan.
4. Tinjau kewajiban sanksi, AML, lisensi, dan penggunaan yang dilarang bersama penasihat yang berkualifikasi.
5. Uji alur pembayaran di lingkungan yang aman sebelum menerima pembayaran produksi.

Jika ada pertanyaan hukum, privasi, yurisdiksi, kustodi, pajak, atau kepatuhan yang belum terselesaikan, jangan luncurkan penerimaan pembayaran Kasway live untuk lingkup tersebut.

## Apa yang dibaca selanjutnya

- [Model Sumber Kode](https://docs.kasway.xyz/getting-started/source-model) menjelaskan apa yang source-available dan apa yang tetap closed source.
- [Platform Fee](https://docs.kasway.xyz/getting-started/fee-explanation) menjelaskan besaran platform fee Kasway dan apa yang dibayarinya.
- [Fee Delegation](https://docs.kasway.xyz/payments/fee-delegation) menjelaskan fitur pembayaran yang menentukan siapa yang menanggung platform fee.
- [Alur Pembayaran KPR-1](https://docs.kasway.xyz/payments/kpr1-payment-flow) menjelaskan siklus hidup pembayaran dan batas kepercayaan.
- [Model Keamanan](https://docs.kasway.xyz/operations/security-model) menjelaskan apa yang dikontrol Kasway dan apa yang tidak dikontrolnya.
- [Webhook dan Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) menjelaskan perilaku fulfillment dan replay.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
