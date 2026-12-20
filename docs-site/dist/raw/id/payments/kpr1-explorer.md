---
title: "KPR-1 Explorer API"
description: "Pencarian fakta pembayaran KPR-1 yang publik dan read-only untuk explorer dan verifikasi wallet."
canonical_url: "https://docs.kasway.xyz/id/payments/kpr1-explorer"
---
# KPR-1 Explorer API

Kasway menyediakan endpoint explorer KPR-1 publik sehingga wallet, pelanggan, dan UI explorer tanpa dukungan dapat memeriksa fakta pembayaran yang terverifikasi tanpa kredensial merchant.

Explorer ini sengaja dibuat sempit: ia membaca record intent KPR-1 Kasway, observation, dan settlement-credit yang dipersistensi. Ia tidak me-relay transaksi, mem-poll TN10, melakukan settle invoice, mengirim webhook, mengantre job perbaikan, atau memutasi state invoice/pembayaran.

## Lookup key

Anda dapat mencari fakta pembayaran KPR-1 yang sama dengan:

- intent id: `/api/explorer/kpr1/intents/{intentId}`
- payment request hash / canonical hash: `/api/explorer/kpr1/payment-requests/{canonicalHash}`
- observed transaction id: `/api/explorer/kpr1/transactions/{txId}`
- safe invoice public id: `/api/explorer/kpr1/invoices/{publicId}`

Lookup transaksi menerima filter query `network` dan `assetId` opsional ketika sebuah transaction id mungkin ambigu di antara rail.

## Bahasa state publik

Response explorer menormalisasi data lifecycle KPR-1 internal menjadi state yang aman untuk wallet:

- `not_observed`: intent diketahui, tetapi belum ada transaksi yang dikirim atau diamati.
- `submitted_unobserved`: Kasway memiliki transaction id yang dikirim tetapi belum ada observation yang cocok.
- `observed_unverified`: sebuah transaksi diamati tetapi belum lulus/menyelesaikan verifikasi.
- `failed_verification`: fakta verifier yang dipersistensi menunjukkan transaksi gagal pada pemeriksaan KPR-1.
- `verified_pending_settlement`: output terverifikasi, tetapi settlement credit atau bukti invoice terbayar belum lengkap.
- `settled`: terdapat settlement credit, observation yang ter-settle, intent yang ter-settle, atau bukti invoice terbayar.
- `expired`: intent kedaluwarsa sebelum settlement.
- `unsupported`: intent berada dalam state yang tidak didukung untuk verifikasi explorer.

Reason code adalah string stabil seperti `intent_expired`, `amount_mismatch`, `script_hash_mismatch`, atau `missing_required_merchant_net_output`.

## Required outputs dan fakta covenant

Response menyertakan peran required output, alamat, jumlah dalam sompi, dan apakah setiap output diamati dan cocok. Field covenant mencakup template id/version, script hash, dan metadata artifact terkompilasi yang masuk allowlist bila tersedia.

Ringkasan default menghilangkan intent kanonis lengkap. Wallet yang perlu memvalidasi payload KPR-1 yang ditandatangani dapat memanggil `/api/explorer/kpr1/intents/{intentId}/wallet-verification` atau menambahkan `?variant=wallet` pada endpoint lookup.

## Bukti settlement (self-verifying)

Endpoint lookup di atas melaporkan pandangan yang dipersistensi Kasway — flag verified/settled-nya menggema record tersimpan. Untuk jaminan lebih kuat, endpoint **bukti settlement** menghitung ulang jawabannya alih-alih mempercayai flag tersimpan:

- `/api/explorer/kpr1/intents/{intentId}/settlement-proof`
- `/api/explorer/kpr1/invoices/{publicId}/settlement-proof`

Setiap response bukti:

- **Menghitung ulang canonical hash** dari signed intent tersimpan dan melaporkan apakah cocok dengan `canonicalHash` yang dipublikasikan (`proof.canonicalHashMatches`).
- **Memverifikasi ulang tanda tangan ed25519** atas payload kanonis tanpa-tanda-tangan terhadap public key penandatangan yang dipublikasikan (`proof.signature.verified`, disertai `proof.signature.publicKey` agar Anda bisa mengulang pemeriksaan sendiri secara offline).
- Menampilkan **config commitment** (`proof.configCommitment`) yang diikat ke dalam signed intent — lihat [Apa itu KPR-1](https://docs.kasway.xyz/payments/what-is-kpr1#configuration-commitment).
- Mengembalikan **transaksi settlement on-chain** (`settlement.settlementTxId`, plus `releaseTxId`/`refundTxId`) dan alamat covenant, sehingga siapa pun dapat mengonfirmasi hasilnya secara independen di node Kaspa mana pun — custody dan payout ditegakkan on-chain oleh covenant, bukan oleh response ini.

`proof.selfVerified` bernilai `true` hanya bila hash dan tanda tangan sama-sama valid. Karena response menyertakan intent kanonis lengkap dan public key, pihak ketiga tidak perlu mempercayai flag "paid" Kasway — mereka dapat mereproduksi setiap pemeriksaan.

## Batasan privasi

Response explorer tidak pernah mengekspos serialisasi Lucid mentah, user/store id merchant, invoice id numerik, metadata/item invoice, external id, PII pelanggan, alamat pembayar, API key, secret, data webhook, atau payload transaksi yang ditandatangani.

Lookup invoice public id hanya mengembalikan fakta pembayaran KPR-1 yang sama yang tersedia dari lookup key lainnya.

## Rate limit

Endpoint explorer bersifat publik dan dibatasi rate-nya. Response menyertakan header `X-RateLimit-*` standar, dan bucket yang habis mengembalikan `429 Too Many Requests` dengan `Retry-After`.

Lihat [referensi KPR-1 Explorer API](https://docs.kasway.xyz/reference/kpr-1-explorer) yang dihasilkan untuk skema request dan response.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
