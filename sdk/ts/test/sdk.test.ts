import assert from "node:assert/strict";
import { describe, it } from "node:test";

import {
  DEFAULT_BASE_URL,
  KaswayClient,
  KaswayError,
  buildAuthorizeUrl,
  computeCodeChallenge,
  computeWebhookSignature,
  generatePkcePair,
  verifyWebhookSignature,
} from "../src/index.ts";
import type { OauthTokenResponse } from "../src/index.ts";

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

describe("OAuth PKCE helpers", () => {
  it("computes deterministic S256 challenges matching RFC 7636 test vector", () => {
    const verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
    assert.equal(
      computeCodeChallenge(verifier),
      "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM",
    );
  });

  it("generates valid PKCE pairs and authorize URLs", () => {
    const pair = generatePkcePair();
    assert.equal(pair.codeChallengeMethod, "S256");
    assert.ok(pair.codeVerifier.length >= 43 && pair.codeVerifier.length <= 128);
    assert.equal(computeCodeChallenge(pair.codeVerifier), pair.codeChallenge);
    assert.throws(() => generatePkcePair(16), RangeError);

    const url = new URL(
      buildAuthorizeUrl({
        baseUrl: "https://kasway.xyz/",
        clientId: "kwo_abc",
        redirectUri: "https://pos.example.com/callback",
        codeChallenge: pair.codeChallenge,
        scopes: ["commerce:invoices:read", "commerce:invoices:write"],
        state: "st_123",
        webhookUrl: "https://pos.example.com/webhooks/kasway",
      }),
    );
    assert.equal(url.origin + url.pathname, "https://kasway.xyz/oauth/authorize");
    assert.equal(url.searchParams.get("client_id"), "kwo_abc");
    assert.equal(url.searchParams.get("code_challenge_method"), "S256");
    assert.equal(url.searchParams.get("scope"), "commerce:invoices:read commerce:invoices:write");
    assert.equal(url.searchParams.get("state"), "st_123");
    assert.equal(url.searchParams.get("webhook_url"), "https://pos.example.com/webhooks/kasway");
  });

  it("exposes generated oauth client methods", async () => {
    const calls: Array<{ url: string; init?: RequestInit }> = [];
    const client = new KaswayClient({
      baseUrl: "https://api-sandbox.kasway.xyz/api",
      fetch: async (input, init) => {
        calls.push({ url: String(input), init });
        return new Response(
          JSON.stringify({
            access_token: "kwt_scoped",
            token_type: "bearer",
            store_id: "store_123",
            scope: "commerce:invoices:read",
          }),
          { status: 200 },
        );
      },
    });

    const res = await client.oauth.postOauthToken<OauthTokenResponse>({
      grant_type: "authorization_code",
      code: "kwc_1",
      client_id: "kwo_1",
      redirect_uri: "https://pos.example.com/callback",
      code_verifier: "a-very-long-pkce-code-verifier-value-1234567890",
    });
    assert.equal(res.store_id, "store_123");
    assert.equal(calls[0].url, "https://api-sandbox.kasway.xyz/api/oauth/token");
  });
});
