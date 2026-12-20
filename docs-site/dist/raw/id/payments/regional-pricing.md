---
title: "Harga Regional"
description: "Konfigurasikan negara yang dapat dijual berlingkup store dan harga inventaris per-negara yang tepat tanpa asumsi FX, pajak, pengiriman, atau kepatuhan."
canonical_url: "https://docs.kasway.xyz/id/payments/regional-pricing"
---
# Harga Regional

> Konfigurasikan negara yang dapat dijual berlingkup store dan harga inventaris per-negara yang tepat tanpa asumsi FX, pajak, pengiriman, atau kepatuhan.

Harga regional memungkinkan merchant menjual item inventaris yang sama dengan harga atomik KAS yang berbeda tergantung pada negara yang dipilih pelanggan.

Fitur ini sengaja dibuat sempit: Kasway menyelesaikan harga dari konfigurasi merchant, men-snapshot hasilnya pada invoice, dan tidak menghitung pajak, pengiriman, bea cukai, ketersediaan legal, atau konversi FX.

## Sumber kebenaran

Gunakan negara billing atau shipping yang dipilih pelanggan saat membuat invoice:

```json [Regional invoice country]
{
  "storeId": 1,
  "customerCountryCode": "US",
  "items": [{ "inventoryId": 42, "quantity": 1 }]
}
```

Geo-IP mungkin berguna sebagai UI advisory di masa depan, tetapi ia tidak boleh secara diam-diam menimpa `customerCountryCode` yang dikirim.

## Konfigurasikan negara yang dapat dijual

Pengaturan regional berlingkup store. Gunakan [Ambil pengaturan harga regional](https://docs.kasway.xyz/reference/regional-pricing#get-api-regional-pricing-settings) dan [Perbarui pengaturan harga regional](https://docs.kasway.xyz/reference/regional-pricing#put-api-regional-pricing-settings) untuk memilih di mana store menjual dan bagaimana perilaku harga tepat yang hilang.

`fallbackPolicy` mengontrol harga per-negara yang tepat yang hilang:

| Policy | Perilaku |
| --- | --- |
| `fail_closed` | Pembuatan invoice gagal ketika tidak ada harga regional yang tepat. |
| `allow_default_price` | Pembuatan invoice dapat menggunakan harga default inventaris ketika tidak ada harga regional yang tepat. |

Jika sebuah store memiliki daftar negara yang dapat dijual, pembuatan invoice gagal ketika `customerCountryCode` tidak ada dalam daftar tersebut.

## Konfigurasikan harga per-negara yang tepat

Gunakan [Daftar harga regional inventaris](https://docs.kasway.xyz/reference/regional-pricing#get-api-inventories-id-regional-prices), [Upsert harga regional inventaris](https://docs.kasway.xyz/reference/regional-pricing#put-api-inventories-id-regional-prices), dan [Hapus harga regional inventaris](https://docs.kasway.xyz/reference/regional-pricing#delete-api-inventories-id-regional-prices-countrycode) untuk harga per-inventaris.

Jumlah harga regional adalah string integer atomik dan dikunci berdasarkan negara dan asset pembayaran:

```json [Regional price upsert]
{
  "storeId": 1,
  "prices": [
    { "countryCode": "US", "currency": "KAS", "unitAmount": "120000000" },
    { "countryCode": "CA", "currency": "KAS", "unitAmount": "130000000" }
  ]
}
```

Kasway tidak mengonversi mata uang. `currency` harga regional harus cocok dengan `paymentAsset` invoice selama resolusi.

## Perilaku snapshot invoice

Untuk item invoice yang didukung inventaris, jangan kirim `unitAmount`. Kasway menyelesaikan harga di sisi server dan men-snapshot:

- invoice `pricingCountryCode`
- item `pricingCountryCode`
- item `pricingCurrency`
- item `pricingSource` (`regional_price` atau `default_price`)
- item `regionalPriceId` ketika harga regional yang tepat digunakan

Pengeditan catalog atau harga regional kemudian tidak memutasi invoice historis atau pembacaan checkout publik.

Item invoice manual tetap menggunakan `name`, `quantity`, dan `unitAmount` eksplisit; mereka tidak menerima snapshot harga regional.

## Keterbatasan

Harga regional bukan saran pajak, perhitungan pengiriman, penanganan bea cukai, penegakan ketersediaan legal, atau penyaringan kepatuhan. Merchant tetap bertanggung jawab untuk memutuskan di mana mereka dapat menjual dan pajak atau bea apa yang berlaku.


## Sitemap

See the full [sitemap](https://docs.kasway.xyz/sitemap.md) for all pages.
