---
title: "Idempotency, Rate Limit & Retry"
description: "Cara retry panggilan API Kasway dengan aman — deduplikasi invoice via externalId, header rate-limit yang harus dipatuhi, dan kebijakan retry pengiriman webhook yang persis."
canonical_url: "https://docs.kasway.xyz/id/payments/idempotency-rate-limits-retries"
---
# Idempotency, Rate Limit & Retry

> Cara retry panggilan API Kasway dengan aman — deduplikasi invoice via externalId, header rate-limit yang harus dipatuhi, dan kebijakan retry pengiriman webhook yang persis.

Panggilan jaringan bisa gagal lalu di-retry. Halaman ini menjelaskan cara retry
dengan aman terhadap API Kasway dan apa yang diharapkan dari retry pengiriman
webhook.

## Pembuatan invoice idempoten (via `externalId`)

API **tidak** memakai header `Idempotency-Key` saat ini. Sebagai gantinya,
pembuatan invoice dideduplikasi berdasarkan **`externalId`** — referensi stabil
milikmu untuk satu invoice logis (id order, id cart, dsb.).

- Kirim `externalId` yang stabil saat membuat invoice.
- Jika `externalId` itu sudah pernah dipakai oleh akunmu, API merespons
**`422`** dengan `External id has already been used` — dan **tidak** membuat
invoice kedua.
- Jadi saat retry setelah timeout, kamu tidak akan double-charge: entah panggilan
pertama sudah membuat invoice (lalu retry kena 422), atau belum (lalu retry yang
membuatnya).

Karena 422 tidak me-replay respons asli, perlakukan sebagai "sudah dibuat":
saat create yang di-retry mengembalikan `422` dengan pesan itu, ambil invoice
yang ada berdasarkan `externalId`-nya lalu lanjutkan dari sana.

> Selalu set `externalId` dari id durable milikmu sendiri, dibuat **sebelum**
> percobaan pertama, supaya setiap retry membawa nilai yang sama.

## Rate limit

Endpoint yang dibatasi mengembalikan header standar di setiap respons:

| Header | Arti |
| --- | --- |
| `X-RateLimit-Limit` | jumlah request yang diizinkan dalam window saat ini |
| `X-RateLimit-Remaining` | sisa request dalam window |
| `X-RateLimit-Reset` | Unix epoch **detik** saat window di-reset |
| `Retry-After` | (hanya pada `429`) detik yang harus ditunggu sebelum retry |

Saat menerima **`429 Too Many Requests`**, tunggu minimal `Retry-After` detik,
lalu retry dengan exponential backoff + jitter. Jangan retry lebih rapat dari
window — pantau `X-RateLimit-Remaining` dan melambat sebelum mencapai nol.

## Retry pengiriman webhook

Jika endpoint-mu tidak mengembalikan `2xx`, Kasway me-retry pengiriman dengan
**exponential backoff**. Ada tiga profil retry; **balanced** adalah default:

| Profil | Maks percobaan | Delay dasar | Backoff |
| --- | --- | --- | --- |
| Conservative | 3 | 30s | `30s × 2^(n-1)` |
| Balanced (default) | 5 | 60s | `60s × 2^(n-1)` |
| Aggressive | 7 | 15s | `15s × 2^(n-1)` |

Jadi pengiriman balanced dicoba kira-kira pada 0s, +60s, +120s, +240s, +480s
sebelum ditandai gagal setelah percobaan ke-5. Redirect (`3xx`) dianggap gagal
dan tidak pernah diikuti — arahkan endpoint ke URL finalnya.

### Buat handler-mu idempoten

Karena sebuah webhook bisa terkirim lebih dari sekali (mis. retry setelah `2xx`-mu
lambat), **key handler-mu pada id event** dan abaikan event yang sudah pernah
diproses.

### Verifikasi tanda tangan

Setiap pengiriman membawa:

- `X-Kasway-Timestamp` — Unix epoch detik saat payload ditandatangani.
- `X-Kasway-Signature` — `sha256=<hex HMAC>` dari `timestamp.rawBody`.

Hitung ulang HMAC atas `timestamp.rawBody`, bandingkan secara constant-time, dan
tolak timestamp di luar window toleransi (300s adalah default yang masuk akal)
untuk mencegah replay. Tolak apa pun yang tidak terverifikasi.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
