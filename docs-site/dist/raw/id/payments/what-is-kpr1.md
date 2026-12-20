---
title: "KPR-1"
description: "Penjelasan dalam bahasa sederhana tentang Kaspa Payment Request v1, pembayaran covenant, penyusunan pembayaran, pengiriman ke jaringan, finalisasi, dan settlement merchant."
canonical_url: "https://docs.kasway.xyz/id/payments/what-is-kpr1"
---
# KPR-1

> Penjelasan dalam bahasa sederhana tentang Kaspa Payment Request v1, pembayaran covenant, penyusunan pembayaran, pengiriman ke jaringan, finalisasi, dan settlement merchant.

KPR-1 berarti **Kaspa Payment Request v1**. Ini adalah format payment request yang digunakan Kasway untuk pembayaran covenant non-custodial.

Sederhananya, KPR-1 adalah instruksi pembayaran yang lebih pintar dibanding QR code alamat biasa. QR code biasa umumnya berkata: "bayar ke alamat ini." QR KPR-1 berkata: "ambil payment request bertanda tangan ini, periksa aturannya, susun pembayaran yang tepat, lalu minta pelanggan menyetujuinya."

Struktur tambahan itu memungkinkan Kasway dan wallet yang kompatibel melindungi alur pembayaran tanpa Kasway menyimpan private key pelanggan maupun merchant.

<callout color="primary" icon="i-lucide-key-round">

Kasway menandatangani payment request agar wallet dapat memverifikasi bahwa request tersebut benar-benar berasal dari Kasway. Wallet pelanggan menandatangani transaksi yang sebenarnya. Kasway tidak menerima private key pelanggan.

</callout>

Wallet Kasway secara default menggunakan Testnet 10 dan menyertakan network switcher Mainnet. Wallet memperlakukan QR code KPR-1 sebagai request bertanda tangan, bukan fallback ke alamat, dan menjaga penandatanganan transaksi tetap lokal di wallet.

## Mengapa KPR-1 ada

Pembayaran Kasway membutuhkan lebih banyak informasi dibanding satu alamat tujuan. Sebuah pembayaran mungkin perlu mencakup:

- Total nominal invoice.
- Alamat payout merchant.
- Output fee Kasway.
- Output pajak opsional.
- Jaringan dan aset.
- Waktu kedaluwarsa.
- Template covenant yang disetujui dan script hash.
- Bukti bahwa request ditandatangani oleh Kasway.

Jika checkout hanya menampilkan alamat biasa, wallet yang tidak mendukung bisa secara tidak sengaja mengirim pembayaran yang melewatkan beberapa required outputs. Misalnya, wallet itu mungkin hanya membayar alamat merchant dan menghilangkan output fee atau output pajak. KPR-1 mencegah hal itu dengan menjadikan seluruh aturan pembayaran bagian dari alur wallet.

## KPR-1 dalam satu gambar

```mermaid
sequenceDiagram
  participant Merchant as Merchant system
  participant Checkout as Checkout or POS
  participant Wallet as Customer wallet
  participant Kasway as Kasway API
  participant Network as Payment network

  Merchant->>Kasway: Create invoice
  Kasway-->>Merchant: Return paymentRequestUri
  Merchant-->>Checkout: Show KPR-1 QR
  Checkout-->>Wallet: Present payment request
  Wallet->>Kasway: Fetch signed KPR-1 intent
  Kasway-->>Wallet: Return rules, outputs, and expiry
  Wallet->>Wallet: Verify request and sign locally
  Wallet->>Network: Broadcast signed transaction
  Wallet->>Kasway: Submit txId or signed payload
  Kasway->>Network: Observe payment evidence
  Kasway->>Kasway: Verify outputs and covenant metadata
  Kasway-->>Merchant: Mark invoice paid and send webhook
```

Gagasan pentingnya adalah pembayaran tidak dianggap selesai hanya karena wallet mengirimkan sebuah transaction id. Kasway menunggu sampai dapat mengamati dan memverifikasi transaksi tersebut.

## Apa itu covenant?

**Covenant** adalah aturan yang melekat pada bagaimana koin boleh dibelanjakan atau dialirkan. Anda bisa membayangkannya seperti instruksi pembayaran yang dapat diperiksa oleh jaringan dan sistem verifikasi.

Pembayaran biasa berkata:

> Kirim nominal ini ke alamat ini.

Pembayaran covenant dapat berkata:

> Pembayaran ini harus mengikuti template yang disetujui ini, menyertakan output persis ini, dan memenuhi kondisi-kondisi ini.

Untuk alur KPR-1 Kasway, covenant digunakan untuk mendukung split settlement. Artinya pembayaran dapat mewajibkan output terpisah seperti:

| Output | Makna dalam bahasa sederhana |
| --- | --- |
| `merchant_net` | Nominal yang seharusnya diterima merchant. |
| `kasway_fee` | Tujuan fee platform Kasway. |
| `tax` | Tujuan pajak opsional yang dikendalikan merchant saat tax splits aktif. |

Pelanggan tetap menyetujui satu pembayaran di wallet. Di balik layar, transaksi memuat required outputs alih-alih mengirim semuanya ke satu alamat dan berharap nantinya dibagi.

## Aturan apa yang ditegakkan oleh covenant?

KPR-1 menggunakan template covenant yang disetujui alih-alih membiarkan setiap merchant membuat script khusus. Template saat ini dirancang untuk split settlement.

KPR-1 intent yang bertanda tangan memberi tahu wallet dan Kasway:

- Template mana yang diizinkan.
- Versi template mana yang diizinkan.
- Script hash mana yang harus muncul dalam bukti pembayaran.
- Output mana yang harus ada.
- Alamat dan nominal mana yang harus digunakan.
- Kapan payment request kedaluwarsa.

Ini memberi semua pihak checklist yang sama. Wallet memeriksa request sebelum pelanggan menyetujuinya. Kasway memeriksa transaksi yang teramati sebelum invoice di-settle.

## Settlement covenant

Setiap invoice KPR-1 di-settle melalui **covenant** — hanya ada satu model settlement, dan sama untuk setiap invoice. Wallet membayar satu output ke sebuah alamat covenant P2SH yang diturunkan dari template split-settlement yang disetujui. Karena hanya satu output ke satu alamat, bahkan wallet sederhana pun dapat mendanainya. Pembagian menjadi `merchant_net`, `kasway_fee`, dan `tax` kemudian ditegakkan oleh jaringan saat covenant di-settle, sehingga tidak ada pihak yang dapat mengalihkan atau melewatkan sebuah output.

<callout color="neutral" icon="i-lucide-scale">

Covenant yang sama juga mengatur **bagaimana dana dilepas** — rilis normal, rilis otomatis, refund, hingga penyelesaian sengketa. Pelanggan tidak pernah dapat me-refund dirinya sendiri, dan keputusan sengketa tidak bergantung pada satu kunci Kasway. Lihat [Penyelesaian Sengketa](https://docs.kasway.xyz/payments/dispute-resolution).

</callout>

Dana tidak pernah dipegang oleh Kasway. Dana dipegang oleh covenant, dan hanya jaringan Kaspa yang menegakkan aturannya. KPR-1 intent yang bertanda tangan mencatat ketentuan covenant, sehingga wallet dan Kasway sepakat tentang bagaimana pembayaran harus disusun dan diverifikasi sebelum pelanggan menyetujuinya.

## Komitmen konfigurasi

Konfigurasi tarif merchant — alamat payout, pajak, revenue split, dan platform fee — dirangkum sebagai **komitmen konfigurasi**: sebuah hash SHA-256 atas konfigurasi yang dinormalisasi. Komitmen ini deterministik, sehingga konfigurasi yang sama selalu menghasilkan hash yang sama, dan tidak bergantung pada nominal invoice mana pun.

Setiap signed KPR-1 intent membawa `configCommitment` ini. Karena ia berada di dalam signed intent, ia tercakup oleh tanda tangan dan canonical hash intent, serta terikat ke covenant yang didanai pelanggan. Merchant dapat mempublikasikan komitmen mereka saat ini (dikembalikan pada resource setup), lalu pelanggan — atau auditor — dapat memastikan bahwa konfigurasi yang terikat pada pembayaran mereka persis sama dengan yang dipublikasikan merchant, membuktikan bahwa ia tidak ditukar antara publikasi dan mint.

<callout color="neutral" icon="i-lucide-fingerprint">

Komitmen tidak membocorkan konfigurasi; ia memungkinkan siapa pun **memeriksa** konfigurasi yang sudah mereka miliki terhadap konfigurasi yang benar-benar digunakan. [Bukti settlement](https://docs.kasway.xyz/payments/kpr1-explorer#bukti-settlement-self-verifying) menggemakan `configCommitment` bersama hash yang dihitung ulang dan pemeriksaan tanda tangan.

</callout>

## Bagaimana pembayaran KPR-1 disusun

Pembayaran KPR-1 dimulai ketika merchant membuat invoice.

1. **Kasway menghitung nominal yang diperlukan.**<br>
 Kasway mulai dari total invoice. Ia menghitung nominal merchant-net, fee Kasway, dan tax split opsional apa pun.
2. **Kasway memilih template covenant yang diizinkan.**<br>
 KPR-1 v1 menggunakan template split-settlement yang tetap. Ini membuat pembayaran dapat diprediksi dan mencegah script buatan merchant yang belum ditinjau.
3. **Kasway membuat payment intent.**<br>
 Intent adalah instruksi pembayaran yang terstruktur. Ia mencakup invoice, nominal, kedaluwarsa, jaringan, required outputs, metadata template, dan detail tampilan merchant.
4. **Kasway menandatangani intent.**<br>
 Tanda tangan memungkinkan wallet memastikan bahwa instruksi belum diubah. Jika seseorang mengutak-atik nominal, alamat output, kedaluwarsa, atau template, verifikasi akan gagal.
5. **Checkout menampilkan QR code KPR-1.**<br>
 QR tidak perlu memuat seluruh transaksi. QR mengarahkan wallet ke intent yang bertanda tangan dan menyertakan hash agar wallet dapat memastikan bahwa ia mengambil request yang diharapkan.

## Bagaimana aturan dikirim ke jaringan

Aturan covenant mencapai jaringan melalui transaksi yang disusun dan ditandatangani wallet.

Alurnya adalah:

1. Wallet membaca KPR-1 intent yang bertanda tangan.
2. Wallet memeriksa tanda tangan, kedaluwarsa, jaringan, nominal, dan required outputs.
3. Wallet menyusun transaksi menggunakan template covenant yang disetujui.
4. Transaksi menyertakan required outputs dan metadata covenant/script.
5. Pelanggan menyetujui dan menandatangani di wallet mereka.
6. Wallet bisa langsung melakukan broadcast transaksi yang sudah ditandatangani, atau memberikan transaksi yang sudah ditandatangani kepada Kasway untuk di-relay.

Kasway dapat membantu me-relay transaksi yang sudah ditandatangani, tetapi tidak dapat mengubah apa yang ditandatangani pelanggan. Jika wallet melakukan broadcast langsung, Kasway menerima transaction id-nya. Jika Kasway me-relay, ia hanya me-relay payload yang sudah ditandatangani.

<callout color="success" icon="i-lucide-shield-check">

Wallet adalah penandatangan. Jaringan menerima transaksi yang sudah ditandatangani. Kasway mengamati dan memverifikasi hasilnya sebelum memperbarui invoice.

</callout>

## Bagaimana pembayaran difinalisasi

KPR-1 memiliki beberapa langkah progres. Tidak semuanya sama dengan "paid".

| Langkah | Maknanya |
| --- | --- |
| Submitted | Wallet memberi Kasway sebuah transaction id atau transaksi yang sudah ditandatangani. |
| Observed | Kasway menemukan kandidat bukti transaksi di jaringan. |
| Verified | Transaksi yang teramati cocok dengan KPR-1 intent yang bertanda tangan. |
| Settled | Kasway mencatat kredit pembayaran dan memajukan invoice. |
| Paid | Status invoice yang dihadapkan ke merchant telah lengkap. |

Kasway memverifikasi transaksi yang teramati terhadap intent yang bertanda tangan. Ia memeriksa jaringan yang diharapkan, nominal, transaction id, covenant/script hash, output payout merchant, output pajak opsional, output fee Kasway, dan kebijakan konfirmasi.

Jika ada yang tidak cocok, Kasway fails closed. Artinya ia tidak diam-diam menandai invoice sebagai paid. Sebagai gantinya ia mencatat ketidakcocokan untuk ditinjau operasi.

## Bagaimana merchant menerima dananya

KPR-1 dirancang agar dana merchant masuk ke alamat payout Kaspa milik merchant sendiri sebagai bagian dari transaksi pembayaran pelanggan.

Merchant tidak menunggu Kasway menerima dana lalu membayarkannya secara manual nanti. Sebagai gantinya:

1. Merchant mengonfigurasi alamat payout milik merchant.
2. Kasway menyertakan alamat itu sebagai required output `merchant_net` dalam KPR-1 intent yang bertanda tangan.
3. Wallet pelanggan menyusun transaksi yang membayar output itu secara langsung.
4. Kasway memverifikasi bahwa transaksi jaringan benar-benar menyertakan output merchant yang benar.
5. Kasway menandai invoice sebagai paid hanya setelah verifikasi dan kebijakan settlement lolos.

Sinyal akuntansi merchant adalah invoice yang paid atau webhook, bukan event submission awal dari wallet. Untuk integrasi, sinyal fulfillment yang normal adalah `invoice.paid`.

## Mengapa KPR-1 non-custodial

KPR-1 menjaga batas custody tetap jelas:

- Wallet pelanggan memiliki penandatanganan pelanggan.
- Merchant memiliki alamat payout merchant.
- Kasway menandatangani instruksi pembayaran, bukan transaksi pelanggan.
- Kasway memverifikasi bukti transaksi sebelum settlement.
- Kasway tidak menyimpan seed phrase pelanggan atau private key merchant untuk pembayaran invoice KPR-1.

Ini berbeda dengan alur custodial di mana pemroses pembayaran menerima dana lebih dulu lalu memindahkannya ke merchant kemudian.

## Apa yang terjadi jika sebuah wallet tidak mendukung KPR-1?

Wallet yang tidak mendukung sebaiknya berhenti dengan jelas alih-alih mencoba membayar ke alamat fallback. Pembayaran ke alamat biasa tidak membawa intent yang bertanda tangan, template covenant, kedaluwarsa, atau aturan required output.

Itulah mengapa integrasi checkout dan POS sebaiknya menampilkan `paymentRequestUri` sebagai QR code. Mereka tidak boleh mengubah invoice KPR-1 menjadi QR alamat biasa.

## Apa yang dibaca selanjutnya

- [KPR-1 Payment Flow](https://docs.kasway.xyz/payments/kpr1-payment-flow) menjelaskan siklus hidup langkah demi langkah.
- [Tax Splits](https://docs.kasway.xyz/payments/tax-splits) menjelaskan output pajak opsional.
- [Wallet Conformance](https://docs.kasway.xyz/payments/wallet-conformance) menjelaskan apa yang harus diverifikasi wallet yang kompatibel.
- [Errors and Statuses](https://docs.kasway.xyz/operations/errors-and-statuses) menjelaskan status progres dan kegagalan.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
