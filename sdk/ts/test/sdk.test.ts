import assert from "node:assert/strict";
import { describe, it } from "node:test";

import {
  DEFAULT_BASE_URL,
  KaswayClient,
  KaswayError,
  computeWebhookSignature,
  verifyWebhookSignature,
} from "../src/index.ts";

describe("KaswayClient", () => {
  it("normalizes trailing slashes, omits empty query params, and encodes path segments", async () => {
    const calls: Array<{ url: string; init?: RequestInit }> = [];
    const client = new KaswayClient({
      baseUrl: "https://api-sandbox.kasway.xyz/api///",
      bearerToken: "kwt_test",
      internalToken: "internal_secret",
      fetch: async (input, init) => {
        calls.push({ url: String(input), init });
        return new Response(JSON.stringify({ ok: true }), { status: 200 });
      },
    });

    const res = await client.public.getNetworksByNetwork("tn 10/a?b#c");
    assert.deepEqual(res, { ok: true });
    assert.equal(calls.length, 1);
    assert.equal(calls[0].url, "https://api-sandbox.kasway.xyz/api/networks/tn%2010%2Fa%3Fb%23c");

    const headers = calls[0].init?.headers as Record<string, string>;
    assert.equal(headers.Authorization, "Bearer kwt_test");
    assert.equal(headers["x-internal-api-token"], "internal_secret");

    await client.request("GET", "stores", {
      query: { page: 2, empty: "", missing: undefined, nil: null },
    });
    assert.equal(calls[1].url, "https://api-sandbox.kasway.xyz/api/stores?page=2");
    assert.equal(DEFAULT_BASE_URL, "https://api-sandbox.kasway.xyz/api");
  });

  it("decodes structured JSON API errors and falls back cleanly on non-JSON bodies", async () => {
    const jsonClient = new KaswayClient({
      fetch: async () =>
        new Response(JSON.stringify({ message: "Invoice expired", code: "invoice_expired" }), {
          status: 422,
          headers: { "content-type": "application/json" },
        }),
    });

    await assert.rejects(
      () => jsonClient.public.getNetworks(),
      (err: unknown) => {
        assert.ok(err instanceof KaswayError);
        assert.equal(err.status, 422);
        assert.equal(err.message, "Invoice expired");
        assert.equal(err.code, "invoice_expired");
        return true;
      },
    );

    const htmlClient = new KaswayClient({
      fetch: async () =>
        new Response("<html><body>502 Bad Gateway</body></html>", {
          status: 502,
          headers: { "content-type": "text/html" },
        }),
    });

    await assert.rejects(
      () => htmlClient.public.getNetworks(),
      (err: unknown) => {
        assert.ok(err instanceof KaswayError);
        assert.equal(err.status, 502);
        assert.match(err.rawBody, /502 Bad Gateway/);
        assert.equal(err.code, undefined);
        return true;
      },
    );
  });
});

describe("verifyWebhookSignature", () => {
  const secret = "whsec_test_123";
  const timestamp = "1700000000";
  const body = '{"event":"invoice.paid","id":"inv_1"}';
  const validSig = computeWebhookSignature(secret, timestamp, body);

  it("accepts a valid signature within tolerance", () => {
    assert.equal(
      verifyWebhookSignature({
        secret,
        timestamp,
        body,
        signature: validSig,
        maxAgeSeconds: 300,
        nowSeconds: 1700000120,
      }),
      true,
    );
  });

  it("rejects tampered body, wrong secret, missing prefix, uppercase hex, wrong length, bad/expired timestamp", () => {
    assert.equal(
      verifyWebhookSignature({ secret, timestamp, body: `${body} `, signature: validSig }),
      false,
    );
    assert.equal(
      verifyWebhookSignature({ secret: "wrong", timestamp, body, signature: validSig }),
      false,
    );
    assert.equal(
      verifyWebhookSignature({ secret, timestamp, body, signature: validSig.replace("sha256=", "") }),
      false,
    );
    assert.equal(
      verifyWebhookSignature({ secret, timestamp, body, signature: `sha256=${validSig.slice(7).toUpperCase()}` }),
      false,
    );
    assert.equal(
      verifyWebhookSignature({ secret, timestamp, body, signature: "sha256=deadbeef" }),
      false,
    );
    assert.equal(
      verifyWebhookSignature({
        secret,
        timestamp: "not-a-number",
        body,
        signature: computeWebhookSignature(secret, "not-a-number", body),
        maxAgeSeconds: 300,
        nowSeconds: 1700000000,
      }),
      false,
    );
    assert.equal(
      verifyWebhookSignature({
        secret,
        timestamp,
        body,
        signature: validSig,
        maxAgeSeconds: 300,
        nowSeconds: 1700000500,
      }),
      false,
    );
  });
});
