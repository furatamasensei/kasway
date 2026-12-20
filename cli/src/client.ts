import { loadConfig } from "./config.js";

export class CliError extends Error {
  status?: number;
  constructor(message: string, status?: number) {
    super(message);
    this.status = status;
  }
}

export interface RequestOptions {
  method?: string;
  body?: unknown;
  query?: Record<string, string | number | boolean | undefined>;
  token?: string;
  baseUrl?: string;
  skipAuth?: boolean;
}

export async function apiRequest<T = any>(endpoint: string, opts: RequestOptions = {}): Promise<T> {
  const cfg = loadConfig();
  const baseUrl = (opts.baseUrl || cfg.baseUrl).replace(/\/+$/, "");
  const normalized = endpoint.startsWith("/api/")
    ? endpoint
    : `/api/${endpoint.replace(/^\/+/, "")}`;

  const url = new URL(`${baseUrl}${normalized}`);
  if (opts.query) {
    for (const [k, v] of Object.entries(opts.query)) {
      if (v !== undefined && v !== "") {
        url.searchParams.set(k, String(v));
      }
    }
  }

  const headers: Record<string, string> = { Accept: "application/json" };
  const token = opts.token ?? cfg.token;
  if (!opts.skipAuth && token) {
    headers.Authorization = `Bearer ${token}`;
  }

  let body: string | undefined;
  if (opts.body !== undefined) {
    headers["Content-Type"] = "application/json";
    body = JSON.stringify(opts.body);
  }

  const res = await fetch(url.toString(), {
    method: opts.method ?? "GET",
    headers,
    body,
  });

  const text = await res.text();
  if (!res.ok) {
    let message = `HTTP ${res.status}`;
    try {
      const parsed = JSON.parse(text);
      if (parsed?.message) message = parsed.message;
      if (parsed?.errors && typeof parsed.errors === "object") {
        const first = Object.values(parsed.errors).flat()[0];
        if (typeof first === "string") message = first;
      }
    } catch {
      if (text.trim()) message = text.trim().slice(0, 240);
    }
    throw new CliError(message, res.status);
  }

  if (res.status === 204 || !text.trim()) return undefined as T;
  return JSON.parse(text) as T;
}

export function requireStore(flagStore?: string): string {
  const cfg = loadConfig();
  const store = flagStore || cfg.activeStore;
  if (!store) {
    throw new CliError(
      "No active store selected. Run `kasway stores use <store_public_id>` or pass `--store <store_public_id>`.",
    );
  }
  return store;
}
