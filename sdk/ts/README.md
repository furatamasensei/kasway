# @kasway/sdk (TypeScript)

Official TypeScript SDK for the Kasway API (`resources/openapi.json`).

## Quickstart

```ts
import { KaswayClient, verifyWebhookSignature } from "@kasway/sdk";

const client = new KaswayClient({
  baseUrl: "https://api-sandbox.kasway.xyz/api",
  bearerToken: process.env.KASWAY_TOKEN,
});

const networks = await client.public.getNetworks();
const invoice = await client.invoices.postStoresByStoreInvoices("store_id", {
  amount: "10.00",
  currency: "USD",
});

const ok = verifyWebhookSignature({
  secret: process.env.KASWAY_WEBHOOK_SECRET!,
  timestamp: req.headers.get("x-kasway-timestamp") ?? "",
  body: rawBody,
  signature: req.headers.get("x-kasway-signature") ?? "",
  maxAgeSeconds: 300,
});
```

## Regenerate from OpenAPI

```bash
node ../../sdk/scripts/generate.mjs
```

## Test

```bash
npm test
```
