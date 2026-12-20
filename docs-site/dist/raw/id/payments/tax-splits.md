---
title: "Output Pajak dan Split"
description: "Konfigurasikan output pajak dan split opsional yang dikendalikan merchant untuk pembayaran covenant KPR-1."
canonical_url: "https://docs.kasway.xyz/id/payments/tax-splits"
---
# Output Pajak dan Split

> Konfigurasikan output pajak dan split opsional yang dikendalikan merchant untuk pembayaran covenant KPR-1.

Output pajak dan split memungkinkan merchant mengalirkan sebagian dari setiap pembayaran KPR-1 ke alamat Kaspa yang dikonfigurasi. Ini adalah pengaturan store yang bersifat opt-in.

Gunakan output pajak ketika merchant sudah mengetahui persentase pajak yang ingin mereka kumpulkan. Gunakan output split ketika merchant ingin setiap pembayaran didistribusikan ke partner, tim, lokasi, atau akun lain yang dikendalikan merchant.

<callout color="warning" icon="i-lucide-triangle-alert">

Kasway tidak menghitung kewajiban pajak atau memberikan nasihat pajak. Merchant mengendalikan persentase dan alamat tujuan. Kasway hanya mengubah konfigurasi itu menjadi required outputs pembayaran KPR-1.

</callout>

## Cara kerjanya

Ketika tax dan split payments dinonaktifkan, pembayaran KPR-1 mempertahankan output normal:

- `merchant_net`
- `kasway_fee`

Ketika tax diaktifkan, Kasway menambahkan required output `tax`. Ketika split payments diaktifkan, Kasway menambahkan satu required output `split` untuk setiap baris split yang dikonfigurasi.

Nominal pajak dan split dihitung dari `totalAmount` invoice menggunakan matematika integer basis-point. Sisa pembulatan apa pun tetap berada di `merchant_net`.

```mermaid
sequenceDiagram
  participant Merchant
  participant Kasway
  participant Wallet
  participant Network

  Merchant->>Kasway: Save tax and split settings
  Merchant->>Kasway: Create invoice
  Kasway->>Kasway: Calculate merchant_net, tax, split, and kasway_fee outputs
  Kasway-->>Wallet: Signed KPR-1 intent with required outputs
  Wallet->>Wallet: Verify outputs before signing
  Wallet->>Network: Broadcast transaction with all required outputs
  Kasway->>Network: Observe transaction
  Kasway->>Kasway: Settle only if every required output matches
```

## Mengaktifkan output pajak

Perbarui setup merchant dengan `kaspa.taxEnabled`, `kaspa.taxAddress`, dan `kaspa.taxPercentage`.

```http [Update merchant setup]
PUT /api/setup
```

```json [Enable tax output]
{
  "kaspa": {
    "mainAddress": "kaspa:merchantaddress",
    "taxEnabled": true,
    "taxAddress": "kaspa:taxaddress",
    "taxPercentage": 7.5
  }
}
```

`taxAddress` hanya diperlukan ketika `taxEnabled` bernilai `true`. `taxPercentage` harus lebih besar dari `0`, mendukung paling banyak dua angka di belakang koma, dan harus menyisakan ruang untuk output split dan fee platform Kasway agar output merchant-net tetap positif.

## Mengaktifkan output split

Set `kaspa.splitEnabled` dan sediakan hingga 5 baris `splitAddresses`.

```json [Enable split outputs]
{
  "kaspa": {
    "mainAddress": "kaspa:merchantaddress",
    "splitEnabled": true,
    "splitAddresses": [
      {
        "identifier": "partner-a",
        "address": "kaspa:partneraddressa",
        "percentage": 15
      },
      {
        "identifier": "partner-b",
        "address": "kaspa:partneraddressb",
        "percentage": 10
      }
    ]
  }
}
```

Batasan split:

- Maksimum 5 alamat split.
- Setiap baris harus mendefinisikan `identifier`, `address`, dan `percentage`.
- Setiap `address` harus berupa alamat Kaspa yang valid.
- Setiap `percentage` harus lebih besar dari `0` dan mendukung paling banyak dua angka di belakang koma.
- Jumlah persentase split harus `100` atau kurang.

Saldo sisa apa pun setelah pajak, output split, dan fee Kasway dikirim ke output `merchant_net` merchant.

Lihat [Setup](https://docs.kasway.xyz/reference/setup) dan [Stores](https://docs.kasway.xyz/reference/stores) untuk skema request dan response yang persis.

## Perilaku checkout dan wallet

Invoice dan respons checkout mengekspos output yang dikonfigurasi dalam `requiredOutputs`. Output split menyertakan `identifier` dan `percentage` yang didefinisikan merchant.

```json [Required outputs example]
{
  "requiredOutputs": [
    { "role": "merchant_net", "address": "kaspa:merchantaddress", "amountSompi": "74500000" },
    { "role": "tax", "address": "kaspa:taxaddress", "amountSompi": "7500000" },
    {
      "role": "split",
      "identifier": "partner-a",
      "percentage": 15,
      "address": "kaspa:partneraddressa",
      "amountSompi": "15000000"
    },
    { "role": "kasway_fee", "address": "kaspa:feeaddress", "amountSompi": "3000000" }
  ]
}
```

Wallet harus mempertahankan setiap required output secara persis. Jika transaksi yang teramati menghilangkan sebuah output, mengubah sebuah alamat, atau mengubah sebuah nominal, Kasway tidak melakukan settlement atas invoice tersebut.

## Menonaktifkan output pajak atau split

Set `taxEnabled` atau `splitEnabled` ke `false`. Kasway menghapus konfigurasi pajak atau split yang tersimpan untuk setup Kaspa.

Payment intent KPR-1 di masa depan tidak akan lagi menyertakan tipe output yang dinonaktifkan. Intent yang sudah ditandatangani tetap mempertahankan output yang dibuat bersamanya.

## Catatan operasional

- Pengaturan pajak dan split hanya memengaruhi intent KPR-1 yang baru.
- Invoice yang sangat kecil dapat ditolak ketika output yang dikonfigurasi akan dibulatkan menjadi `0` sompi.
- Persentase split dan pajak independen dari fee delegation. Fee delegation mengendalikan siapa yang membayar fee platform Kasway.

## Apa yang dibaca selanjutnya

- [Fee Delegation](https://docs.kasway.xyz/payments/fee-delegation) menjelaskan siapa yang membayar fee platform Kasway.
- [KPR-1 Payment Flow](https://docs.kasway.xyz/payments/kpr1-payment-flow) menjelaskan verifikasi required output.
- [Wallet Conformance](https://docs.kasway.xyz/payments/wallet-conformance) menjelaskan pemeriksaan di sisi wallet.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
