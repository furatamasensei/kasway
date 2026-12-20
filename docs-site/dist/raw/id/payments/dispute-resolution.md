---
title: "Penyelesaian Sengketa"
description: "Bagaimana covenant escrow Kasway melepas dana melalui jalur berlapis — rilis optimistic, penyelesaian damai dua pihak, dan panel arbiter M-of-N — tanpa menjadikan Kasway hakim tunggal."
canonical_url: "https://docs.kasway.xyz/id/payments/dispute-resolution"
---
# Penyelesaian Sengketa

> Bagaimana covenant escrow Kasway melepas dana melalui jalur berlapis — rilis optimistic, penyelesaian damai dua pihak, dan panel arbiter M-of-N — tanpa menjadikan Kasway hakim tunggal.

Pembayaran KPR-1 mode covenant menahan dana di sebuah alamat escrow on-chain sampai jelas ke mana dana harus pergi. Halaman ini menjelaskan **bagaimana dana itu dilepas** — pada jalur normal maupun ketika terjadi sengketa antara pelanggan dan merchant.

Kuncinya: dana tidak pernah dipegang oleh Kasway. Ia dipegang oleh covenant, dan hanya jaringan Kaspa yang menegakkan aturannya. Penyelesaian sengketa bekerja secara **berlapis (tiered)** — mulai dari yang paling sederhana, dan hanya naik ke tingkat berikutnya bila diperlukan.

<callout color="primary" icon="i-lucide-shield-check">

**Invariant paling penting:** pelanggan **tidak pernah** dapat mengembalikan dananya sendiri secara sepihak. Pengembalian dana selalu memerlukan tanda tangan merchant atau arbiter. Ini melindungi merchant dari pelanggan yang telah menerima barang lalu mengklaim "tidak sampai" untuk meminta refund. Aturan ini ditegakkan oleh script covenant, bukan oleh kebijakan Kasway.

</callout>

## Langkah awal untuk semua kasus

1. **Pelanggan mendanai covenant.** Dana terkunci on-chain — belum menjadi milik merchant, dan tidak dapat ditarik kembali oleh pelanggan.
2. **Merchant melihat dana sudah terkunci** lalu memenuhi pesanan.

Sisanya adalah pertanyaan: ke mana dana dilepas? Itulah yang menentukan tier.

## Tier 0 — Jalur lancar (optimistic)

Mayoritas transaksi berhenti di sini.

- **Rilis dikonfirmasi** — pelanggan menyetujui bahwa pesanan diterima, dan covenant melepas split (`merchant_net`, `kasway_fee`, `tax`) ke tujuan masing-masing.
- **Rilis otomatis (capture)** — bila pelanggan diam melewati tenggat waktu, siapa pun dapat memicu pelepasan permissionless ke merchant. Ini melindungi merchant dari pelanggan yang telah menerima barang lalu menghilang.
- **Refund sukarela merchant** — merchant dapat mengembalikan dana penuh ke pelanggan kapan saja.

Tidak ada pihak ketiga yang terlibat di tier ini.

## Tier 1 — Penyelesaian damai (dua pihak)

Ketika ada masalah sebagian (barang kurang atau tidak persis sesuai) dan kedua pihak mau berkompromi, mereka menyepakati pembagian dana — misalnya sebagian dikembalikan ke pelanggan, sisanya ke merchant.

Kedua pihak menandatangani transaksi penyelesaian. Karena keduanya menandatangani seluruh set output, dua tanda tangan itu **sudah menjadi persetujuan atas pembagian yang persis**. Pembagiannya bebas, selama kedua pihak setuju. Tidak butuh arbiter.

## Tier 2 — Panel arbiter (M-of-N)

Bila kedua pihak buntu, sengketa naik ke sebuah **panel arbiter** — misalnya ambang **2 dari 3** arbiter independen.

<callout color="neutral" icon="i-lucide-users">

Panel arbiter **disepakati oleh kedua pihak saat pendanaan**, dan **kunci publik Kasway tidak termasuk di dalamnya**. Kasway bukan hakim tunggal. Karena kedua pihak menyetujui panel di awal, keputusan panel adalah keputusan yang mereka pilih sendiri — bukan keputusan Kasway.

</callout>

Panel meninjau bukti, lalu ambang tanda tangan panel menentukan hasil: rilis ke merchant, atau refund ke pelanggan. Setiap anggota panel menandatangani secara independen; Kasway hanya mengumpulkan dan menyiarkan tanda tangan yang diberikan kepadanya. Covenant hanya menghormati keputusan yang mencapai ambang M-of-N dari anggota panel yang benar — satu tanda tangan Kasway tidak akan pernah bisa memindahkan dana.

<callout color="neutral" icon="i-lucide-shield-check">

Kasway menjalankan mekanik settlement tetapi **secara struktural dilarang menjadi anggota panel**: di produksi, platform menolak untuk berjalan kecuali panel arbiter independen telah dikonfigurasi, dan menolak panel apa pun yang memuat kunci Kasway sendiri. Tidak ada jalur "Kasway memutuskan sendiri" dalam deployment yang live.

</callout>

## Ringkasan perlindungan

|  | Pelanggan | Merchant |
| --- | --- | --- |
| **Terlindung dari** | Merchant membawa kabur dana (dana terkunci dulu, lepas setelah beres) | Klaim refund palsu (pelanggan tak bisa refund sendiri; rilis otomatis bila diam) |
| **Jalur lancar** | Konfirmasi terima → selesai | Dibayar setelah konfirmasi atau setelah tenggat |
| **Bila ada masalah** | Damai → arbiter; makin naik makin netral | Sama; setiap tingkat menuntut bukti, bukan sekadar klaim |

## Prinsip yang tidak berubah

- **Non-custodial.** Kasway tidak pernah memegang dana pelanggan maupun key payout merchant. Dana ada di covenant.
- **Ditegakkan jaringan.** Setiap pelepasan — rilis, refund, atau keputusan arbiter — ditegakkan oleh script covenant pada konsensus Kaspa. Tidak ada pihak yang dapat mengalihkan output.
- **Kasway bukan hakim tunggal.** Keputusan sengketa tidak bergantung pada satu kunci Kasway. Panel arbiter yang disepakati memegang peran itu.

## Selanjutnya

- [KPR-1](https://docs.kasway.xyz/payments/what-is-kpr1) menjelaskan covenant, split settlement, dan dana merchant dalam bahasa sederhana.
- [Alur Pembayaran KPR-1](https://docs.kasway.xyz/payments/kpr1-payment-flow) menjelaskan lifecycle dan batas kepercayaan.
- [Model Keamanan](https://docs.kasway.xyz/operations/security-model) menjelaskan postur non-custodial Kasway.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
