---
title: "Langganan Berulang"
description: "Terima pembayaran berulang dengan Kasway melalui invoice siklus otomatis yang dibayar di checkout, atau wallet autopay dari Subscription Pocket yang non-custodial."
---
# Langganan Berulang


Langganan berulang memungkinkan merchant menagih pelanggan pada interval tetap. Kasway mendukung dua cara menagih setiap siklus penagihan:

| Mode pembayaran     | Cara siklus dibayar                                                                                                                                                              |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `recurring_invoice` | Kasway otomatis menerbitkan invoice biasa setiap kali sebuah siklus jatuh tempo. Pelanggan membayarnya melalui alur checkout atau POS seperti biasa.                                 |
| `wallet_autopay`    | Pelanggan mengaktifkan autopay sekali dari Kasway mobile wallet — sebuah **Subscription Pocket** — mendanainya, dan Kasway menagih setiap siklus secara otomatis. Kasway tidak pernah memegang kunci pelanggan. |

Gunakan halaman ini ketika Anda perlu memahami model dan lifecycle-nya. Gunakan [referensi Subscriptions API](/id/reference/subscriptions) untuk field dan request body yang tepat.

::: info
Langganan pelanggan merchant berbeda dari store entitlement Kasway. Halaman ini membahas paket penagihan pelanggan yang dibuat merchant. Untuk satu store yang sudah termasuk, store tambahan berbayar, `storeId`, normalisasi provider KAS/Stripe, perilaku disabled/grace, dan keamanan setup clone/copy/sync, lihat [Langganan Multi-Store](/id/payments/multi-store-subscriptions).
:::

## Model sekilas

| Objek                 | Tujuan                                                                                                       |
| --------------------- | ------------------------------------------------------------------------------------------------------------ |
| Subscription plan     | Syarat komersial yang dapat digunakan ulang: jumlah, network, asset, interval, dan window kedaluwarsa invoice opsional. |
| Subscription customer | Record pelanggan merchant untuk penagihan berulang, dengan external id, email, nama, dan metadata opsional.  |
| Subscription          | Pendaftaran aktif yang mengikat satu pelanggan ke satu snapshot paket dan melacak state jadwal.               |
| Subscription cycle    | Satu periode penagihan untuk satu langganan. Sebuah siklus bergerak melalui pending, invoiced, paid, atau past due. |
| Invoice               | Artefak yang dapat dibayar yang dibuat untuk sebuah siklus. Dibayar di checkout atau POS, atau ditagih dari Subscription Pocket. |

Satu detail penting: sebuah langganan men-snapshot paket saat dibuat. Jika merchant kemudian memperbarui jumlah atau interval paket, langganan yang sudah ada mempertahankan snapshot aslinya. Langganan baru menggunakan paket yang diperbarui.

## 1. Definisikan syarat komersial sekali saja

Buat paket dengan [Buat subscription plan](/id/reference/subscriptions#post-api-commerce-subscription-plans). Sebuah paket menetapkan:

- Jumlah berulang sebagai string atomik.
- Network dan asset pembayaran.
- Interval penagihan sebagai hari, minggu, bulan, atau tahun ditambah jumlah interval.
- Window kedaluwarsa invoice opsional untuk setiap invoice siklus yang dihasilkan.

Paket bersifat harga tetap. Tidak ada trial, prorasi, penggunaan terukur, atau diskon di lapisan langganan. Pengaturan pajak dan split di level store berlaku untuk setiap invoice siklus sama seperti berlaku untuk invoice lainnya.

## 2. Daftarkan pelanggan ke sebuah langganan

Buat atau gunakan ulang pelanggan dengan [Buat subscription customer](/id/reference/subscriptions#post-api-commerce-subscription-customers), lalu buat langganan dengan [Buat subscription](/id/reference/subscriptions#post-api-commerce-subscriptions).

Setiap langganan memerlukan seorang pelanggan, baik dengan:

- Mengirim `customerPublicId` untuk subscription customer yang sudah ada.
- Mengirim objek `customer` inline dan membiarkan Kasway membuat record pelanggan.

`paymentMode` default-nya `recurring_invoice`. Sebuah langganan juga beralih ke `wallet_autopay` secara otomatis ketika pelanggan mengaktifkan Subscription Pocket untuknya.

Jika `startsAt` dihilangkan atau diatur ke waktu saat ini, invoice siklus pertama dibuat segera. Jika `startsAt` berada di masa depan, Kasway menunggu hingga waktu penagihan UTC tersebut. Jadwal dievaluasi dalam UTC; untuk interval bulan dan tahun, rollover kalender mengikuti hari valid terakhir ketika bulan yang lebih pendek tidak memuat hari anchor asli.

## 3. Mode 1: recurring invoice

Dengan `recurring_invoice`, Kasway menerbitkan invoice sesuai jadwal — merchant tidak perlu memanggil apa pun per siklus:

- Ketika sebuah siklus jatuh tempo, Kasway membuat invoice biasa yang ditautkan kembali ke `subscriptionId` dan `subscriptionCycleId`.
- Jika penagihan tertinggal — misalnya sebuah langganan dilanjutkan setelah lama dijeda — Kasway mengejar ketertinggalan dan menerbitkan invoice untuk setiap siklus yang terlewat, bukan hanya yang terbaru.
- Invoice tersebut berperilaku seperti invoice merchant lainnya: dapat ditampilkan pada checkout atau POS, memiliki `paymentRequestUri` biasa, dan ter-settle melalui jalur verifikasi KPR-1 yang sama dengan pembayaran sekali bayar.

```mermaid
sequenceDiagram
  participant Merchant as Merchant system
  participant Kasway as Kasway
  participant Customer as Customer

  Merchant->>Kasway: Create plan, customer, subscription
  Kasway-->>Merchant: subscription.created
  loop Every due cycle
    Kasway->>Kasway: Issue cycle invoice
    Kasway-->>Merchant: subscription.invoice.created
    Merchant-->>Customer: Share checkout link or QR
    Customer->>Kasway: Pay through normal KPR-1 checkout
    Kasway-->>Merchant: invoice.paid
  end
```

Merchant memiliki tanggung jawab atas komunikasi pelanggan dalam mode ini. Kasway mengembalikan identifier invoice dan checkout; merchant memutuskan cara memberi tahu pelanggan atau tempat menampilkan link pembayaran.

## 4. Mode 2: wallet autopay dengan Subscription Pocket

Dengan `wallet_autopay`, pelanggan mengaktifkan autopay sekali dari Kasway mobile wallet dan Kasway menagih setiap siklus secara otomatis:

1. Wallet menyiapkan sebuah **payment cell** untuk langganan tersebut — sebuah alamat on-chain yang script-nya diturunkan dari jumlah payout persis dan interval penagihan paket.
2. Pelanggan mendanai cell dari dalam aplikasi wallet.
3. Ketika sebuah siklus jatuh tempo, Kasway menagih tepat satu siklus dari cell dan menandai invoice siklus tersebut paid. Tidak diperlukan langkah checkout.

```mermaid
sequenceDiagram
  participant Customer as Customer wallet
  participant Kasway as Kasway
  participant Merchant as Merchant system

  Customer->>Kasway: Activate autopay (once)
  Kasway-->>Customer: Cell address to fund
  Customer->>Kasway: Fund cell in-app
  loop Every due cycle
    Kasway->>Kasway: Collect one cycle from the cell
    Kasway-->>Merchant: subscription.invoice.paid
  end
```

### Non-custodial secara konstruksi

- Script on-chain milik cell mengunci jumlah payout persis dan jeda waktu minimum antar penagihan. Kasway hanya bisa memicu pembayaran yang terjadwal — ia tidak bisa mengambil lebih banyak, menagih lebih cepat, atau mengirim dana ke tempat lain.
- Kunci pelanggan tidak pernah meninggalkan wallet mereka. Kasway tidak pernah memegangnya.
- Pelanggan dapat menarik seluruh saldo cell kapan pun, tanpa perlu izin dari merchant maupun Kasway.

### Aturan pendanaan

- **Top-up jumlah berapa pun — tidak ada minimum.** Wallet menyarankan paket yang praktis (misalnya 3, 6, atau 12 siklus), tetapi jumlah berapa pun diterima. Sebuah siklus baru ditagih setelah saldo mencukupi satu siklus penuh.
- **Top-up hanya dari dalam aplikasi wallet.** Kiriman langsung dari exchange atau wallet lain ke alamat cell **tidak** dihitung sebagai saldo langganan. Dana itu tidak hilang — tetap milik pelanggan dan bisa ditarik — tetapi langganan tidak akan melihatnya. Selalu top-up dari dalam aplikasi.
- **Menarik seluruh dana tidak membatalkan langganan.** Langganan tetap aktif; siklus jatuh tempo berikutnya menjadi `past_due` dan merchant menerima webhook `subscription.past_due`. Pembatalan adalah aksi terpisah dan eksplisit — oleh pelanggan dari wallet, atau oleh merchant melalui API.
- **Past due pulih secara otomatis.** Begitu pelanggan melakukan top-up (atau invoice siklus yang terbuka dibayar melalui checkout), siklus tersebut ditagih dan ditandai paid.

## 5. Status siklus

| Status     | Arti                                                                                                               |
| ---------- | ------------------------------------------------------------------------------------------------------------------ |
| `pending`  | Siklus sudah ada tetapi invoice-nya belum diterbitkan.                                                               |
| `invoiced` | Invoice siklus sudah diterbitkan dan dapat dibayar.                                                                  |
| `paid`     | Siklus ter-settle — melalui pembayaran checkout atau penagihan otomatis Subscription Pocket.                         |
| `past_due` | Siklus jatuh tempo tetapi saldo Subscription Pocket tidak mencukupinya. Pulih otomatis saat top-up atau pembayaran.  |

Untuk siklus past due, merchant juga dapat menerbitkan invoice pengganti dengan [Coba ulang invoice langganan past due](/id/reference/subscriptions#post-api-commerce-subscriptions-publicid-invoices-retry). Sebuah retry menerbitkan ulang invoice untuk siklus yang sama dan menambah hitungan percobaan; ia tidak membuat periode penagihan baru.

## 6. Status langganan

| Status      | Arti                                                                                                               |
| ----------- | -------------------------------------------------------------------------------------------------------------------- |
| `active`    | Kasway menagih siklus berikutnya ketika `nextBillingAt` jatuh tempo.                                                 |
| `paused`    | Pembuatan siklus di masa depan berhenti hingga merchant melanjutkan langganan.                                        |
| `cancelled` | Penagihan telah berakhir. Tidak ada siklus baru yang dibuat, dan cell autopay berhenti menagih.                        |

Pause dan cancel hanya memengaruhi penagihan di masa depan; keduanya tidak membatalkan invoice siklus yang sudah terbuka. Setelah pembatalan, sisa saldo Subscription Pocket tetap dapat ditarik oleh pelanggan.

## 7. Webhook memberi tahu Anda state invoice maupun langganan

Berikut event terkait langganan yang dipancarkan Kasway:

| Event                          | Kapan terjadi                                                                     | Payload                                                              |
| ------------------------------ | ---------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| `subscription.created`         | Sebuah langganan dibuat.                                                            | Objek subscription.                                                   |
| `subscription.paused`          | Merchant menjeda langganan.                                                         | Objek subscription.                                                   |
| `subscription.resumed`         | Merchant melanjutkan langganan.                                                     | Objek subscription.                                                   |
| `subscription.cancelled`       | Merchant atau pelanggan membatalkan langganan.                                      | Objek subscription.                                                   |
| `subscription.invoice.created` | Invoice siklus diterbitkan — termasuk siklus catch-up dan retry merchant.           | Objek invoice, tertaut ke subscription dan cycle.                     |
| `invoice.paid`                 | Invoice siklus dibayar melalui alur checkout biasa.                                 | Objek invoice ditambah `settlementTxId`.                              |
| `subscription.invoice.paid`    | Siklus ditagih otomatis dari Subscription Pocket.                                   | Objek invoice ditambah `settlementTxId`.                              |
| `subscription.past_due`        | Siklus jatuh tempo tidak dapat ditagih karena saldo Pocket tidak mencukupi.         | `subscriptionPublicId`, `cyclePublicId`, `invoicePublicId`, `claimTotal`, `activeAmount`. |

Perhatikan perbedaan dua event paid: pembayaran checkout memicu `invoice.paid`, sedangkan penagihan otomatis Subscription Pocket memicu `subscription.invoice.paid`. Jika sistem Anda melacak state penagihan berulang, subscribe ke keduanya dan perlakukan salah satu sebagai sinyal siklus-terbayar.

## 8. Endpoint checkout publik

Kasway wallet menggunakan permukaan publik kecil di bawah `/api/checkout/subscriptions`. `publicId` langganan berperan sebagai capability; setelah sebuah cell berisi dana, aksi destruktif juga memerlukan tanda tangan dari kunci wallet pelanggan.

| Endpoint                                                       | Tujuan                                                                                      |
| -------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| `GET /api/checkout/subscriptions/:publicId`                    | Status langganan: ringkasan paket, posisi penagihan, dan state cell autopay (jika ada).        |
| `POST /api/checkout/subscriptions/:publicId/autopay/prepare`   | Menurunkan cell milik langganan. Body: `{ "refundAddress": "…" }`. Mengembalikan alamat yang harus didanai. |
| `POST /api/checkout/subscriptions/:publicId/autopay`           | Mencatat transaksi pendanaan atau top-up in-app. Body: `{ "txId": "…" }`. Dapat diulang.       |
| `POST /api/checkout/subscriptions/:publicId/cancel`            | Membatalkan langganan. Memerlukan tanda tangan pelanggan setelah cell pernah didanai.          |
| `POST /api/checkout/subscriptions/:publicId/autopay/withdraw/prepare` | Menyiapkan penarikan seluruh saldo. Body: `{ "destinationAddress": "…" }`. Mengembalikan digest untuk ditandatangani. |
| `POST /api/checkout/subscriptions/:publicId/autopay/withdraw`  | Mengirim penarikan yang telah ditandatangani. Body: `{ "signatureHex": "…" }`. **Tidak** membatalkan langganan. |

Sebagai contoh, endpoint status mengembalikan:

```json
{
  "publicId": "sub_…",
  "status": "active",
  "paymentMode": "wallet_autopay",
  "nextBillingAt": "2026-08-01T00:00:00Z",
  "plan": { "name": "Pro", "amount": "1500000000", "intervalUnit": "month", "intervalCount": 1 },
  "cell": { "state": "active", "covenantAddress": "kaspa:…", "activeAmount": "4500000000", "cyclesRemaining": 3 }
}
```

Referensi lengkap tingkat field untuk endpoint ini akan menyusul di API reference.

## Batasan saat ini

- Hanya paket harga tetap: tidak ada trial, prorasi, penggunaan terukur, atau diskon.
- Tidak ada halaman subscribe terkelola atau portal self-service pelanggan. Merchant membagikan link checkout; pelanggan mengelola autopay dari Kasway wallet.
- Tidak ada dunning otomatis di luar menandai siklus `past_due`, memancarkan webhook, dan mengizinkan retry merchant.

## Halaman terkait

- [Alur Pembayaran KPR-1](/id/payments/kpr1-payment-flow) untuk cara setiap invoice yang dihasilkan dibayar.
- [Webhook dan Settlement](/id/operations/webhooks-and-settlement) untuk verifikasi receiver dan replay.
- [Error dan Status](/id/operations/errors-and-statuses) untuk arti state pembayaran dan checkout.
- [Subscriptions API](/id/reference/subscriptions) untuk endpoint dan skema yang tepat.

