---
title: "Errors and Statuses"
description: "Reference the checkout states, payment operation states, KPR-1 lifecycle states, and common wallet errors that determine what each team should do next."
---
# Errors and Statuses


Kasway uses different state layers because different users need different decisions. A customer-facing checkout needs simple language. Merchant operators need more detail. A wallet needs to know whether it can continue safely.

Use this page as a state reference. Use [Checkout](/en/reference/checkout) and [Invoices](/en/reference/invoices) for exact response fields.

## Checkout states

Checkout states are for customer-facing checkout and POS screens.

| State                | Meaning                                                     | Recommended action                                             |
| -------------------- | ----------------------------------------------------------- | -------------------------------------------------------------- |
| `awaiting_payment`   | The invoice is open and waiting for customer payment.       | Show the QR from `paymentRequestUri`.                          |
| `confirming_payment` | Kasway has payment activity or is waiting for verification. | Keep the sale pending. Do not auto-create a duplicate invoice. |
| `paid`               | The invoice is paid.                                        | Complete the sale or show the receipt.                         |
| `expired`            | The payment window has closed.                              | Stop showing the old QR as payable.                            |
| `cancelled`          | The merchant cancelled the invoice.                         | Stop the payment flow.                                         |
| `unavailable`        | Kasway cannot map the state to a normal checkout state.     | Route to support. Do not mark paid.                            |

## Payment operation states

Payment operation states are for merchant operators who need more detail than checkout exposes.

| State               | Meaning                                                                        | Recommended action                                      |
| ------------------- | ------------------------------------------------------------------------------ | ------------------------------------------------------- |
| `awaiting_payment`  | No qualifying payment evidence is available yet.                               | Wait or ask the customer to pay.                        |
| `confirming`        | Payment evidence exists and verification or confirmation is still in progress. | Monitor the timeline. Avoid duplicate collection.       |
| `ready_to_settle`   | Verification passed and settlement can advance.                                | Let settlement jobs or operators complete the workflow. |
| `paid`              | The invoice is settled as paid.                                                | Reconcile, fulfill, or close.                           |
| `underpaid`         | Observed amount is below what the invoice requires.                            | Investigate and resolve through operations.             |
| `overpaid`          | Observed amount is above what the invoice requires.                            | Investigate and record the correct resolution.          |
| `expired`           | The invoice expired before valid settlement.                                   | Do not fulfill without an explicit operations decision. |
| `cancelled`         | The merchant cancelled the invoice.                                            | Do not collect payment on the old invoice.              |
| `unapplied_receipt` | Payment evidence exists but cannot be applied cleanly to the invoice.          | Hold and investigate before applying.                   |

## KPR-1 lifecycle states

KPR-1 lifecycle states are useful for wallet progress and payment verification visibility.

| State         | Meaning                                                     | Recommended action                                                |
| ------------- | ----------------------------------------------------------- | ----------------------------------------------------------------- |
| `submitted`   | Kasway accepted wallet proof.                               | Treat as progress only. Do not fulfill.                           |
| `observed`    | Kasway found candidate transaction evidence.                | Wait for verification.                                            |
| `verified`    | The observed payment matches the invoice requirements.      | Wait for settlement to complete.                                  |
| `settled`     | Kasway recorded the payment credit and settlement advanced. | Merchant systems can rely on invoice paid state or webhook.       |
| `failed`      | The observed payment did not satisfy the invoice rules.     | Investigate mismatch details.                                     |
| `expired`     | The payment request is no longer valid.                     | Ask the customer to use a new invoice if payment is still needed. |
| `unsupported` | The attempted payment path is outside the supported flow.   | Stop unsafe fallback behavior.                                    |

## Common wallet errors

Wallet-facing errors are designed to stop unsafe payment behavior.

| Error                                  | Meaning                                         | Wallet behavior                                                        |
| -------------------------------------- | ----------------------------------------------- | ---------------------------------------------------------------------- |
| `KPR1_INTENT_NOT_FOUND`                | The requested intent cannot be found.           | Stop and ask the customer to refresh checkout.                         |
| `KPR1_INVOICE_NOT_OPEN`                | The invoice is no longer payable.               | Stop. Do not submit new payment proof.                                 |
| `KPR1_INTENT_EXPIRED`                  | The intent expired.                             | Stop and request a new invoice or payment request.                     |
| `KPR1_INTENT_NOT_ACCEPTING_PAYMENTS`   | The request is not accepting wallet payment.    | Stop.                                                                  |
| `KPR1_PAYMENT_PROOF_REQUIRED`          | The submission did not include supported proof. | Ask the wallet to provide `txId` or signed transaction data.           |
| `KPR1_TX_ID_ALREADY_SUBMITTED`         | A transaction id has already been submitted.    | Do not replace it with a different transaction.                        |
| `KPR1_SIGNED_TRANSACTION_RELAY_FAILED` | Relay of the signed transaction failed.         | Report failure and avoid silent retries that may confuse the customer. |
| `KPR1_TX_ID_REQUIRED`                  | The submission needs a transaction id.          | Include the transaction id in the wallet proof.                        |

## Verification failure reasons

An observed transaction can still fail verification. Common reasons include:

- Wrong network or asset.
- Transaction id mismatch.
- Amount mismatch.
- Missing full output data.
- Missing merchant payout output.
- Missing Kasway fee output.
- Payment template or script hash mismatch.
- Expired, cancelled, disabled, or unsupported payment request.

These are real operational states, not display text to hide. Operators should use the invoice timeline to explain the outcome.

