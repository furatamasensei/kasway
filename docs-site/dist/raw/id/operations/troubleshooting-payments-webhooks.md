---
title: "Troubleshooting Pembayaran & Webhook"
description: "Runbook untuk masalah umum pembayaran atau webhook Kasway — invoice macet pending, signature invalid, webhook gagal, intent kedaluwarsa, pembayaran tak terdeteksi — dan cara menyelesaikannya."
canonical_url: "https://docs.kasway.xyz/id/operations/troubleshooting-payments-webhooks"
---
# Troubleshooting Pembayaran & Webhook

> Runbook untuk masalah umum pembayaran atau webhook Kasway — invoice macet pending, signature invalid, webhook gagal, intent kedaluwarsa, pembayaran tak terdeteksi — dan cara menyelesaikannya.

Runbook praktis. Untuk definisi state yang persis lihat
[Errors and Statuses](https://docs.kasway.xyz/operations/errors-and-statuses); untuk perilaku
retry/rate-limit lihat
[Idempotency, Rate Limit & Retry](https://docs.kasway.xyz/payments/idempotency-rate-limits-retries).

## Invoice macet di `pending` / `awaiting_payment`

Pelanggan bilang sudah bayar tapi invoice tidak bergerak.

1. Cek `paymentStatus.totals` invoice — apakah `observed` masih `0`? Berarti belum
 ada yang terlihat on-chain untuk payment address tersebut.
2. Pastikan pembayaran benar-benar masuk ke `paymentAddress` **invoice itu** dan
 di **network yang benar** (bayar TN10 ke invoice mainnet tidak akan cocok).
3. Jika `observed > 0` tapi state `confirming`, ia menunggu konfirmasi
 (`paymentStatus.finality.confirmationsRequired`) — beri waktu.
4. Jika `observed` kurang dari total `invoice` → `underpaid`; pelanggan harus
 menambah. Jika lebih → `overpaid`, tangani kelebihannya sesuai kebijakanmu.
5. Masih nihil padahal dana jelas settle di address/network yang benar → lihat
 "pembayaran tak terdeteksi" di bawah.

## Pembayaran tak terdeteksi observer

Chain menunjukkan transaksi terbayar, tapi Kasway tidak meng-credit-nya.

- Salah address atau network adalah penyebab paling umum — cek ulang keduanya
terhadap invoice.
- Pembayaran harus memenuhi **required outputs** KPR-1 (jumlah + penerima).
Kiriman single-output biasa ke address merchant **bukan** pembayaran KPR-1 dan
tidak akan cocok — bayar via wallet yang KPR-1-aware, bukan kirim address manual.

## `signature_invalid` pada request KPR-1

Wallet menolak request dengan error signature.

- Pastikan wallet memverifikasi terhadap **trusted issuer key yang benar** untuk
network tersebut. Set trusted-key yang kosong/tidak cocok melaporkan request
sebagai tak terverifikasi, bukan valid.
- Pastikan request tidak diubah di tengah jalan — signature mencakup canonical
unsigned intent; perubahan field apa pun membatalkannya.

## Intent kedaluwarsa

Request gagal dengan `expired`.

- Intent KPR-1 membawa `expiresAt`; wallet menolak yang sudah kedaluwarsa. Ini by
design — **terbitkan invoice/intent baru** alih-alih memakai ulang URI lama.
- Jika intent kedaluwarsa *terlalu* cepat untuk alurmu, perpanjang expiry invoice
saat membuatnya.

## Webhook terus gagal

Pengiriman tidak pernah `succeeded`.

1. Endpoint-mu harus mengembalikan **`2xx`**. Redirect `3xx` dianggap gagal dan
 tidak pernah diikuti — arahkan endpoint ke URL HTTPS finalnya.
2. URL harus HTTPS publik yang **tidak** resolve ke address privat/loopback
 (kebijakan SSRF outbound menolaknya, dan mengecek ulang saat pengiriman).
3. Balas **cepat** (pengiriman punya timeout request). Kerjakan yang berat secara
 async: verifikasi signature, enqueue, balas `200`.
4. Hitung HMAC signature atas body request **mentah** — `signature_mismatch`
 biasanya berarti kamu meng-hash body yang sudah di-serialize ulang.
5. Setelah maks percobaan profil (balanced = 5), pengiriman ditandai gagal. Periksa
 status/body respons tersimpan dari pengiriman itu untuk melihat apa yang
 dikembalikan endpoint-mu.

## Kapan eskalasi

Jika invoice settle benar on-chain, di address dan network yang benar, dengan
required outputs KPR-1 terpenuhi, dan tetap tidak ter-credit setelah konfirmasi,
catat `publicId` invoice + `txId` on-chain lalu eskalasikan ke Kasway — itu
masalah settlement, bukan kesalahan klien.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
