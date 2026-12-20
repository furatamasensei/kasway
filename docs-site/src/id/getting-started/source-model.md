---
title: "Model Sumber Kode"
description: "Bagian mana dari Kasway yang source-available dan apa artinya bagi merchant, wallet, dan integrator."
---
# Model Sumber Kode


Kasway V2 bersifat **source-available, bukan sepenuhnya open source**.

::: info
Halaman ini menjelaskan model ketersediaan sumber kode Kasway. Ini bukan pemberian lisensi atau jaminan bahwa setiap program di masa depan akan menggunakan lisensi yang sama.
:::

Program yang dihadapkan ke klien — aplikasi POS, aplikasi Kiosk, contoh-contoh, dan tools integrasi lainnya — direncanakan untuk di-open source. Payment intent yang dihadapkan ke wallet, kontrak API, dan perilaku integrasi tetap terdokumentasi dan dapat diperiksa, sehingga merchant, wallet, dan developer selalu dapat memverifikasi dengan apa mereka berintegrasi.

Payment processor yang di-host itu sendiri tetap closed source. Itu mencakup layanan pemrosesan, kontrol operasional, dan sistem internal yang menjalankan sisi bisnis dari penerimaan pembayaran Kasway.

Hal ini tidak mengubah arah non-custodial produk: Kasway tidak menyimpan dana pelanggan maupun kunci payout merchant. Dana berada di covenant on-chain, dan batas kepercayaan yang penting bagi integrator ditegakkan oleh jaringan Kaspa, bukan oleh kode yang tidak dapat Anda lihat.

## Apa yang dibaca selanjutnya

- [Platform Fee](/id/getting-started/fee-explanation) menjelaskan besaran platform fee Kasway dan apa yang dibayarinya.
- [Model Keamanan](/id/operations/security-model) menjelaskan batas kepercayaan Kasway dan desain non-custodial-nya.
- [Webhook dan Settlement](/id/operations/webhooks-and-settlement) menjelaskan bagaimana hasil paid diverifikasi dan dikirimkan ke sistem merchant.

