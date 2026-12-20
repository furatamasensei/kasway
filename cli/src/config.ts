import fs from "node:fs";
import os from "node:os";
import path from "node:path";

export interface KaswayConfig {
  baseUrl: string;
  token?: string;
  activeStore?: string;
}

const DEFAULT_BASE_URL = "https://api-sandbox.kasway.xyz";

export function configPath(): string {
  return path.join(os.homedir(), ".kasway", "config.json");
}

export function loadConfig(): KaswayConfig {
  const file = configPath();
  let parsed: Partial<KaswayConfig> = {};
  try {
    if (fs.existsSync(file)) {
      parsed = JSON.parse(fs.readFileSync(file, "utf8"));
    }
  } catch {
    parsed = {};
  }

  return {
    baseUrl: (process.env.KASWAY_BASE_URL || parsed.baseUrl || DEFAULT_BASE_URL).replace(/\/+$/, ""),
    token: process.env.KASWAY_API_KEY || process.env.KASWAY_TOKEN || parsed.token,
    activeStore: process.env.KASWAY_STORE || parsed.activeStore,
  };
}

export function saveConfig(next: KaswayConfig): void {
  const file = configPath();
  fs.mkdirSync(path.dirname(file), { recursive: true, mode: 0o700 });
  fs.writeFileSync(file, `${JSON.stringify(next, null, 2)}\n`, { mode: 0o600 });
}

export function clearToken(): void {
  const current = loadConfig();
  delete current.token;
  saveConfig(current);
}
