import { createEndpoints } from "./generated.ts";
import type { KaswayEndpoints, QueryParams } from "./generated.ts";

export const DEFAULT_BASE_URL = "https://api-sandbox.kasway.xyz/api";

export interface KaswayClientOptions {
  baseUrl?: string;
  bearerToken?: string;
  internalToken?: string;
  fetch?: typeof globalThis.fetch;
  headers?: Record<string, string>;
}

export interface RequestOptions {
  query?: QueryParams;
  body?: unknown;
  headers?: Record<string, string>;
  signal?: AbortSignal;
}

export class KaswayError extends Error {
  readonly status: number;
  readonly code?: string;
  readonly rawBody: string;

  constructor(status: number, message: string, rawBody: string, code?: string) {
    super(message);
    this.name = "KaswayError";
    this.status = status;
    this.code = code;
    this.rawBody = rawBody;
  }
}

export class KaswayClient implements KaswayEndpoints {
  readonly baseUrl: string;
  private readonly bearerToken?: string;
  private readonly internalToken?: string;
  private readonly fetchImpl: typeof globalThis.fetch;
  private readonly defaultHeaders: Record<string, string>;

  declare auth: KaswayEndpoints["auth"];
  declare account: KaswayEndpoints["account"];
  declare admin: KaswayEndpoints["admin"];
  declare apiKeys: KaswayEndpoints["apiKeys"];
  declare arbitration: KaswayEndpoints["arbitration"];
  declare checkout: KaswayEndpoints["checkout"];
  declare explorer: KaswayEndpoints["explorer"];
  declare internal: KaswayEndpoints["internal"];
  declare invoices: KaswayEndpoints["invoices"];
  declare oauth: KaswayEndpoints["oauth"];
  declare paymentLinks: KaswayEndpoints["paymentLinks"];
  declare public: KaswayEndpoints["public"];
  declare stores: KaswayEndpoints["stores"];
  declare subscriptions: KaswayEndpoints["subscriptions"];
  declare webhooks: KaswayEndpoints["webhooks"];

  constructor(options: KaswayClientOptions = {}) {
    this.baseUrl = (options.baseUrl ?? DEFAULT_BASE_URL).replace(/\/+$/, "");
    this.bearerToken = options.bearerToken;
    this.internalToken = options.internalToken;
    this.fetchImpl = options.fetch ?? globalThis.fetch;
    this.defaultHeaders = { ...options.headers };

    Object.assign(this, createEndpoints(this));
  }

  buildUrl(path: string, query?: QueryParams): string {
    const normalizedPath = path.startsWith("/") ? path : `/${path}`;
    const url = new URL(`${this.baseUrl}${normalizedPath}`);
    if (query) {
      for (const [key, value] of Object.entries(query)) {
        if (value === undefined || value === null || value === "") continue;
        url.searchParams.set(key, String(value));
      }
    }
    return url.toString();
  }

  async request<T = unknown>(method: string, path: string, options: RequestOptions = {}): Promise<T> {
    const url = this.buildUrl(path, options.query);
    const headers: Record<string, string> = {
      Accept: "application/json",
      ...this.defaultHeaders,
      ...options.headers,
    };

    if (this.bearerToken) {
      headers.Authorization = `Bearer ${this.bearerToken}`;
    }
    if (this.internalToken) {
      headers["x-internal-api-token"] = this.internalToken;
    }

    let body: string | undefined;
    if (options.body !== undefined) {
      headers["Content-Type"] = "application/json";
      body = JSON.stringify(options.body);
    }

    const res = await this.fetchImpl(url, {
      method,
      headers,
      body,
      signal: options.signal,
    });

    const rawBody = await res.text();
    if (!res.ok) {
      let message = `Kasway API error (${res.status})`;
      let code: string | undefined;
      try {
        const parsed = JSON.parse(rawBody) as { message?: unknown; code?: unknown };
        if (typeof parsed.message === "string" && parsed.message.length > 0) {
          message = parsed.message;
        }
        if (typeof parsed.code === "string" && parsed.code.length > 0) {
          code = parsed.code;
        }
      } catch {
        if (rawBody.trim().length > 0) {
          message = rawBody.trim().slice(0, 200);
        }
      }
      throw new KaswayError(res.status, message, rawBody, code);
    }

    if (res.status === 204 || rawBody.length === 0) {
      return undefined as T;
    }
    return JSON.parse(rawBody) as T;
  }
}
