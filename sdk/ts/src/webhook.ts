import { createHmac, timingSafeEqual } from "node:crypto";

export interface VerifyWebhookOptions {
  secret: string;
  timestamp: string;
  body: string | Uint8Array;
  signature: string;
  maxAgeSeconds?: number;
  nowSeconds?: number;
}

const SIGNATURE_PREFIX = "sha256=";

export function computeWebhookSignature(
  secret: string,
  timestamp: string,
  body: string | Uint8Array,
): string {
  const mac = createHmac("sha256", secret);
  mac.update(`${timestamp}.`);
  mac.update(body);
  return `${SIGNATURE_PREFIX}${mac.digest("hex")}`;
}

export function verifyWebhookSignature(options: VerifyWebhookOptions): boolean {
  const { secret, timestamp, body, signature, maxAgeSeconds = 0, nowSeconds } = options;
  if (!secret || !timestamp || !signature) return false;
  if (!signature.startsWith(SIGNATURE_PREFIX)) return false;

  const providedHex = signature.slice(SIGNATURE_PREFIX.length);
  if (!/^[0-9a-f]{64}$/.test(providedHex)) return false;

  if (maxAgeSeconds > 0) {
    if (!/^\d+$/.test(timestamp)) return false;
    const parsed = Number(timestamp);
    if (!Number.isSafeInteger(parsed)) return false;
    const now = nowSeconds ?? Math.floor(Date.now() / 1000);
    if (Math.abs(now - parsed) > maxAgeSeconds) return false;
  }

  const expectedHex = computeWebhookSignature(secret, timestamp, body).slice(SIGNATURE_PREFIX.length);
  const a = Buffer.from(providedHex, "hex");
  const b = Buffer.from(expectedHex, "hex");
  if (a.length !== b.length) return false;
  return timingSafeEqual(a, b);
}
