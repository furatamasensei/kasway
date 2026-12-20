# Changelog

## 0.2.3

- Merge pull request #12 from furatamasensei/feat/kpr1-direct-mode

## 0.2.2

- Support live `pending_finalize` refund-window covenant intents without `scriptHash` prior to finalization.
- Add `isPendingFinalizeIntent` and `verifyFinalizationReceipt` (`escrow_v2` and `escrow_v3`).

## 0.2.1

- Match required KPR-1 outputs 1-to-1 in `verifyKpr1Outputs` to prevent duplicate-output bypass.
- Fail closed in `verifyKpr1Intent` when only one of `observedScriptHash` or `observedOutputs` is provided.
- Validate `sum(outputs.amountSompi) == intent['amountSompi']` using `BigInt` in `verifyKpr1Intent`.

## 0.2.0

- Added OAuth 2.0 Connect with Kasway endpoints (`oauth-clients`, `POST /oauth/authorize`, `POST /oauth/token`).
- Added KPR-1 wallet verification helpers (`parseKpr1PaymentUri`, `canonicalizeJson`, `computeIntentHash`, `verifyEd25519Payload`, `verifyIntentSignature`, `verifyKpr1Outputs`, `verifyKpr1Intent`).

## 0.1.0

- Initial release of `kasway_sdk` covering all 100 paths / 131 operations from OpenAPI 3.1.
- Includes Bearer / internal token auth, typed `KaswayException`, and constant-time HMAC-SHA256 webhook signature verification.
