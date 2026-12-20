---
title: "Webhook dan Settlement"
description: "Penuhi pesanan dari settlement Kasway yang terverifikasi, verifikasi tanda tangan webhook, dan replay pengiriman yang gagal dengan aman tanpa menggandakan aksi bisnis."
---
# Webhook dan Settlement


Panduan how-to ini ditujukan untuk developer dan operator yang menghubungkan hasil pembayaran Kasway dengan sistem merchant.

Kasway memisahkan settlement dari notifikasi. Settlement adalah hasil pembayaran yang terverifikasi. Webhook adalah cara Kasway memberi tahu sistem merchant bahwa hasil atau peristiwa siklus hidup tersebut terjadi.

## 1. Penuhi pesanan dari hasil yang terverifikasi

Jangan penuhi pesanan ketika wallet mengirimkan bukti atau ketika sebuah transaction id pertama kali muncul. Kasway masih perlu mengamati dan memverifikasi pembayaran tersebut.

Gunakan `invoice.paid` sebagai event pemenuhan yang normal. Event ini berarti invoice telah mencapai status bisnis paid setelah Kasway menerapkan aturan settlement.

Berikut event yang dipancarkan Kasway saat ini:

| Event                                                                     | Penggunaan umum                                                                          |
| ------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `invoice.paid`                                                            | Memenuhi pesanan atau menandai penjualan selesai. Terjadi untuk invoice sekali bayar dan untuk invoice siklus langganan yang dibayar melalui checkout. |
| `invoice.refunded`                                                        | Membatalkan pemenuhan setelah refund covenant kembali ke pelanggan.                       |
| `subscription.created`                                                    | Mencerminkan pendaftaran langganan baru.                                                  |
| `subscription.paused` / `subscription.resumed` / `subscription.cancelled` | Menjaga status penagihan berulang tetap selaras dengan sistem merchant.                   |
| `subscription.invoice.created`                                            | Melacak invoice siklus penagihan berulang yang baru.                                      |
| `subscription.invoice.paid`                                               | Memenuhi siklus berulang yang ditagih otomatis dari Subscription Pocket pelanggan.        |
| `subscription.past_due`                                                   | Memulai tindak lanjut merchant ketika siklus jatuh tempo tidak dapat ditagih.             |

Pendaftaran endpoint juga menerima beberapa nama event tambahan yang dicadangkan untuk penggunaan di masa depan, tetapi hanya event di atas yang dipancarkan saat ini.

Gunakan [Recurring Subscriptions](/id/payments/recurring-subscriptions) untuk siklus hidup penagihan dan [Subscriptions API](/id/reference/subscriptions) untuk kontrak yang tepat.

## 2. Konfigurasi endpoint webhook

Kelola penerima dengan API endpoint webhook:

- [List webhooks](/id/reference/webhooks#get-api-webhook-endpoints)
- [Create webhook endpoint](/id/reference/webhooks#post-api-webhook-endpoints)
- [Update webhook endpoint](/id/reference/webhooks#put-api-webhook-endpoints-id)
- [Pause webhook endpoint](/id/reference/webhooks#post-api-webhook-endpoints-id-pause)
- [Resume webhook endpoint](/id/reference/webhooks#post-api-webhook-endpoints-id-resume)
- [Rotate webhook endpoint secret](/id/reference/webhooks#post-api-webhook-endpoints-id-rotate-secret)

Gunakan endpoint yang dijeda selama pemeliharaan penerima. Putar (rotate) secret ketika kredensial mungkin telah terekspos atau ketika mengikuti jadwal rotasi key internal.

## 3. Verifikasi tanda tangan sebelum mempercayai payload

Kasway menandatangani pengiriman webhook. Penerima Anda harus memverifikasi tanda tangan sebelum memproses event.

Gunakan raw request body saat menghitung tanda tangan. Jangan verifikasi terhadap body JSON yang telah di-parse dan di-serialisasi ulang, karena perubahan whitespace atau urutan properti dapat membatalkan pemeriksaan.

Pengiriman webhook menyertakan header seperti:

- `X-Kasway-Event`
- `X-Kasway-Delivery`
- `X-Kasway-Timestamp`
- `X-Kasway-Webhook-Version`
- `X-Kasway-Signature`

Penerima Anda juga harus menyimpan id event atau delivery yang telah diproses. Retry dan replay adalah perilaku operasional yang wajar, sehingga handler harus bersifat idempoten.

## 4. Periksa event dan delivery secara terpisah

Kasway menyimpan event dan setiap upaya delivery secara terpisah:

- Event adalah fakta yang terjadi.
- Delivery adalah satu upaya untuk mengirimkan fakta tersebut ke satu endpoint.

Gunakan:

- [List webhook events](/id/reference/webhooks#get-api-webhook-events)
- [Get webhook event](/id/reference/webhooks#get-api-webhook-events-id)
- [List webhook deliveries](/id/reference/webhooks#get-api-webhook-deliveries)
- [Get webhook delivery](/id/reference/webhooks#get-api-webhook-deliveries-id)

Pemisahan ini membantu pemulihan. Satu delivery yang gagal dapat di-replay tanpa menciptakan event pembayaran baru.

## 5. Replay dengan aman

Lakukan replay pada level yang paling sempit namun bermanfaat:

- Replay sebuah delivery ketika satu endpoint melewatkan satu event.
- Replay sebuah event ketika event yang tersimpan harus dikirim ulang ke subscriber yang aktif.

Gunakan [Replay webhook delivery](/id/reference/webhooks#post-api-webhook-deliveries-id-replay) atau [Replay webhook event](/id/reference/webhooks#post-api-webhook-events-id-replay).

Penerima Anda harus memperlakukan replay sebagai operasi yang aman terhadap duplikasi. Jika sebuah pesanan sudah dipenuhi dari `invoice.paid`, atau sebuah siklus berulang sudah dicatat dari `subscription.invoice.paid`, maka replay harus mengonfirmasi status yang sudah ada alih-alih menjalankan aksi bisnis dua kali.

## Checklist settlement

- Penuhi pesanan dari `invoice.paid`, bukan dari pengiriman wallet.
- Lacak `subscription.invoice.created`, `subscription.invoice.paid`, dan `subscription.past_due` jika Anda mencerminkan status penagihan berulang.
- Verifikasi tanda tangan webhook terhadap raw body.
- Simpan id event atau delivery untuk idempotensi.
- Periksa event dan delivery secara terpisah.
- Replay unit gagal yang terkecil.

