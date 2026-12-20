---
title: "Fee Delegation"
description: "Konfigurasikan apakah merchant menanggung fee platform Kasway atau menampilkannya sebagai service fee yang dibayar pelanggan saat pembayaran."
canonical_url: "https://docs.kasway.xyz/id/payments/fee-delegation"
---
# Fee Delegation

> Konfigurasikan apakah merchant menanggung fee platform Kasway atau menampilkannya sebagai service fee yang dibayar pelanggan saat pembayaran.

Fee delegation adalah fitur pembayaran. Fitur ini mengatur siapa yang menanggung fee platform Kasway untuk pembayaran invoice tertentu.

Gunakan ini ketika checkout harus memutuskan apakah pelanggan hanya melihat nominal invoice yang diminta atau melihat nominal yang diminta ditambah service fee terpisah.

<callout color="neutral" icon="i-lucide-info">

Halaman ini menjelaskan fitur fee delegation. Untuk besaran fee dan apa yang dibayar olehnya, baca [Platform Fee](https://docs.kasway.xyz/getting-started/fee-explanation).

</callout>

## Bagaimana fee delegation memengaruhi checkout

```mermaid
sequenceDiagram
  participant Merchant
  participant Kasway
  participant Checkout
  participant Customer

  Merchant->>Kasway: Create invoice and choose who pays the fee
  alt Merchant pays the fee
    Kasway-->>Checkout: Show the original price
  else Customer pays the fee
    Kasway-->>Checkout: Show price + service fee
  end
  Checkout-->>Customer: Show the total before payment
  Customer->>Checkout: Pay the shown total
  Kasway-->>Merchant: Confirm when payment is verified
```

## Mode yang tersedia

Perilaku default adalah **merchant menanggung fee**. Dalam mode ini, pelanggan membayar nominal pembayaran yang diminta apa adanya. Kasway tetap mengenakan fee platform, tetapi merchant menanggungnya dari hasil settlement alih-alih menambahkannya ke total pelanggan.

Merchant juga dapat memilih **pelanggan membayar fee** dengan membuat invoice yang `feeDelegation`-nya di-set ke `customer_pays`. Dalam mode ini, Kasway menambahkan fee platform ke nominal pembayaran yang diminta sebagai service fee yang terlihat. Checkout sebaiknya menampilkan nominal yang diminta, service fee, dan total yang harus dibayar sebelum pelanggan menyetujui pembayaran.

Untuk mempertahankan perilaku default, hilangkan `feeDelegation` atau set ke `merchant_subsidized`.

## Total checkout

Sebagai contoh, dengan nominal pembayaran yang diminta sebesar `100 KAS`:

| Mode fee | Nominal diminta | Service fee yang ditampilkan ke pelanggan | Total yang harus dibayar pelanggan |
| --- | --- | --- | --- |
| Merchant menanggung fee | `100 KAS` | `0 KAS` | `100 KAS` |
| Pelanggan membayar fee | `100 KAS` | `0.7 KAS` | `100.7 KAS` |

Total pelanggan yang persis sebaiknya dihitung sebelum tampilan pembayaran agar pelanggan melihat nominal yang mereka setujui.

## Perilaku implementasi

Fee delegation ditentukan saat invoice dibuat. Ia memengaruhi total invoice yang dikembalikan oleh API dan nominal checkout yang diminta untuk dibayar oleh wallet.

- Gunakan `merchant_subsidized` ketika merchant ingin pelanggan hanya membayar nominal invoice yang diminta.
- Gunakan `customer_pays` ketika merchant ingin checkout menampilkan fee Kasway sebagai `serviceFeeAmount` di atas `subtotalAmount`.
- Pisahkan network fee dari service fee Kasway. Network fee adalah bagian dari transaksi blockchain di baliknya, bukan bagian dari fitur ini.

## Apa yang dibaca selanjutnya

- [Platform Fee](https://docs.kasway.xyz/getting-started/fee-explanation) menjelaskan besaran fee platform Kasway dan apa yang dibayar olehnya.
- [Tax Splits](https://docs.kasway.xyz/payments/tax-splits) menjelaskan output pajak opsional yang dikendalikan merchant.
- [KPR-1 Payment Flow](https://docs.kasway.xyz/payments/kpr1-payment-flow) menjelaskan siklus hidup pembayaran yang dihadapkan ke wallet dan required outputs.
- [Webhooks and Settlement](https://docs.kasway.xyz/operations/webhooks-and-settlement) menjelaskan bagaimana hasil paid diverifikasi dan dikirim ke sistem merchant.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
