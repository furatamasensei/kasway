import { createHash, randomBytes } from "node:crypto";

import type { ApiScope } from "./generated.ts";

export interface PkcePair {
  codeVerifier: string;
  codeChallenge: string;
  codeChallengeMethod: "S256";
}

export interface BuildAuthorizeUrlOptions {
  baseUrl?: string;
  clientId: string;
  redirectUri: string;
  codeChallenge: string;
  scopes?: ApiScope[];
  state?: string;
  webhookUrl?: string;
}

/**
 * Computes the base64url-encoded SHA-256 PKCE code challenge for a verifier.
 */
export function computeCodeChallenge(codeVerifier: string): string {
  return createHash("sha256").update(codeVerifier, "ascii").digest("base64url");
}

/**
 * Generates a cryptographically random PKCE S256 verifier/challenge pair.
 */
export function generatePkcePair(byteLength = 32): PkcePair {
  if (!Number.isInteger(byteLength) || byteLength < 32 || byteLength > 96) {
    throw new RangeError("byteLength must be an integer between 32 and 96.");
  }
  const codeVerifier = randomBytes(byteLength).toString("base64url");
  return {
    codeVerifier,
    codeChallenge: computeCodeChallenge(codeVerifier),
    codeChallengeMethod: "S256",
  };
}

/**
 * Builds the Kasway `/oauth/authorize` browser redirect URL for Connect with Kasway.
 */
export function buildAuthorizeUrl(options: BuildAuthorizeUrlOptions): string {
  const origin = (options.baseUrl ?? "https://kasway.xyz").replace(/\/+$/, "");
  const url = new URL(`${origin}/oauth/authorize`);
  url.searchParams.set("client_id", options.clientId);
  url.searchParams.set("redirect_uri", options.redirectUri);
  url.searchParams.set("code_challenge", options.codeChallenge);
  url.searchParams.set("code_challenge_method", "S256");
  if (options.scopes?.length) {
    url.searchParams.set("scope", options.scopes.join(" "));
  }
  if (options.state) {
    url.searchParams.set("state", options.state);
  }
  if (options.webhookUrl) {
    url.searchParams.set("webhook_url", options.webhookUrl);
  }
  return url.toString();
}
