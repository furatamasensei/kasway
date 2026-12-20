---
title: "POS Integration"
description: "Build a checkout or POS flow that renders the correct Kasway payment request, polls status, and handles pending or exception states safely."
---
# POS Integration


This how-to guide is for POS and checkout teams. It assumes a merchant has already created an invoice and your screen needs to help the customer pay it.

The POS has a narrow job: show the right payment request, keep the cashier informed, and complete the sale only when Kasway says the invoice is paid.

## 1. Render the QR from `paymentRequestUri`

Use the `paymentRequestUri` returned with the invoice as the QR code payload.

Use `paymentRequestUri` as the wallet handoff because it carries the signed payment request, hash, expiry, network, and required output instructions.

The checkout display should show:

- Requested amount, service fee when present, and total amount due.
- Regional pricing country/source when the invoice includes `pricingCountryCode` or item `pricingSource` snapshots.
- Merchant or store name.
- QR code from `paymentRequestUri`.
- Current checkout state.
- Expiry or cancellation message when the invoice is no longer payable.

## 2. Poll public checkout status

Use the public checkout invoice endpoint to update the screen:

```http [Checkout status request]
GET /api/checkout/invoices/:publicId
```

See [Get public checkout invoice](/en/reference/checkout#get-api-checkout-invoices-publicid) for the response payload.

Use `checkoutState` for the main cashier experience. Deeper payment fields can help support or diagnostics, but they should not make the POS guess settlement on its own.

## 3. Map states to cashier actions

| `checkoutState`      | POS behavior                                                                                       |
| -------------------- | -------------------------------------------------------------------------------------------------- |
| `awaiting_payment`   | Show the QR and ask the customer to pay.                                                           |
| `confirming_payment` | Keep the sale pending and wait. Do not auto-create a replacement invoice.                          |
| `paid`               | Complete the sale and show the receipt.                                                            |
| `expired`            | Stop showing the old QR as payable. Create a new invoice only if the merchant still wants payment. |
| `cancelled`          | Stop the payment flow.                                                                             |
| `unavailable`        | Ask support to investigate. Do not mark paid.                                                      |

## 4. Handle regional pricing failures clearly

When creating inventory-backed invoices for a store that uses regional pricing, collect the customer's selected country and send `customerCountryCode`. If Kasway returns a validation error because the country is unsupported or no price exists under `fail_closed`, stop the payment flow and ask the customer to choose a supported region or contact the merchant.

Do not recalculate prices in the POS after invoice creation. Public checkout reads return persisted invoice and item regional snapshots.

## 5. Avoid duplicate payment requests

When a payment is `confirming_payment`, the customer may already have acted. Creating a new invoice automatically can cause double payment attempts or cashier confusion.

Use a support path when confirmation takes too long. When contacting support, include the invoice `publicId`, `paymentReference`, and any visible `txId`.

## 6. Escalate partial or mismatched payment activity

Some payment activity is not a successful sale. Underpayment, overpayment, expired payment, cancelled invoice payment, or missing required output cases should not become POS success states.

Route these cases to merchant support so they can be reviewed instead of completed as a sale.

## POS checklist

- Use `paymentRequestUri` for the QR payload.
- Poll `GET /api/checkout/invoices/:publicId`.
- Send `customerCountryCode` before invoice creation when regional pricing is configured.
- Treat `paid` as the only successful checkout completion state.
- Stop showing old QR codes after expiry or cancellation.
- Do not create duplicate invoices while payment is confirming.
- Send stuck, underpaid, overpaid, or unapplied receipt cases to support.

