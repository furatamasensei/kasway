import { execFile } from "node:child_process";
import http from "node:http";
import readline from "node:readline/promises";
import { stdin as input, stdout as output } from "node:process";
import { apiRequest, CliError } from "./client.js";
import { clearToken, loadConfig, saveConfig } from "./config.js";

function openBrowser(url: string): void {
  const platform = process.platform;
  if (platform === "win32") {
    execFile("cmd.exe", ["/c", "start", "", url], () => {});
  } else if (platform === "darwin") {
    execFile("open", [url], () => {});
  } else {
    execFile("xdg-open", [url], () => {});
  }
}

export async function loginWithBrowser(baseUrl: string): Promise<string> {
  return new Promise<string>((resolve, reject) => {
    const server = http.createServer((req, res) => {
      const reqUrl = new URL(req.url || "/", "http://127.0.0.1");
      if (reqUrl.pathname !== "/callback") {
        res.writeHead(404);
        res.end("Not Found");
        return;
      }

      const token = reqUrl.searchParams.get("token");
      if (!token) {
        res.writeHead(400, { "Content-Type": "text/html; charset=utf-8" });
        res.end("<h1>Login failed</h1><p>Missing token in callback.</p>");
        cleanup();
        reject(new CliError("Browser callback did not include a token."));
        return;
      }

      res.writeHead(200, { "Content-Type": "text/html; charset=utf-8" });
      res.end(
        "<!doctype html><html><body style='font-family:system-ui;background:#0e0e11;color:#fff;display:flex;align-items:center;justify-content:center;height:100vh;margin:0'><div><h1 style='color:#73cba9'>Kasway CLI connected</h1><p>You can close this tab and return to your terminal.</p></div></body></html>",
      );
      cleanup();
      resolve(token);
    });

    const timeout = setTimeout(() => {
      cleanup();
      reject(new CliError("Timed out waiting for browser login (2 minutes)."));
    }, 120_000);

    function cleanup() {
      clearTimeout(timeout);
      server.close();
    }

    server.listen(0, "127.0.0.1", () => {
      const addr = server.address();
      if (!addr || typeof addr === "string") {
        cleanup();
        reject(new CliError("Failed to start local callback server."));
        return;
      }
      const callbackUrl = `http://127.0.0.1:${addr.port}/callback`;
      const loginUrl = `${baseUrl.replace(/\/+$/, "")}/sign-in?cli_callback=${encodeURIComponent(callbackUrl)}`;
      console.error(`Opening browser to sign in: ${loginUrl}`);
      console.error("Waiting for authentication callback...");
      openBrowser(loginUrl);
    });
  });
}

export async function loginWithCredentials(
  baseUrl: string,
  email?: string,
  password?: string,
): Promise<string> {
  let resolvedEmail = email;
  let resolvedPassword = password;

  if (!resolvedEmail || !resolvedPassword) {
    const rl = readline.createInterface({ input, output });
    try {
      if (!resolvedEmail) resolvedEmail = (await rl.question("Email: ")).trim();
      if (!resolvedPassword) resolvedPassword = await rl.question("Password: ");
    } finally {
      rl.close();
    }
  }

  const res = await apiRequest<{ token?: string; access_token?: string }>("/login", {
    method: "POST",
    baseUrl,
    skipAuth: true,
    body: {
      email: resolvedEmail,
      password: resolvedPassword,
      token: "cli",
    },
  });

  const token = res?.token || res?.access_token;
  if (!token) throw new CliError("Server did not return a bearer token.");
  return token;
}

export async function handleLogin(flags: Record<string, string | boolean>): Promise<any> {
  const cfg = loadConfig();
  const baseUrl =
    (typeof flags["base-url"] === "string" && flags["base-url"]) || cfg.baseUrl;

  let token: string;
  if (typeof flags["api-key"] === "string" && flags["api-key"]) {
    token = flags["api-key"].trim();
  } else if (
    flags.email !== undefined ||
    flags.password !== undefined ||
    flags.credentials === true
  ) {
    token = await loginWithCredentials(
      baseUrl,
      typeof flags.email === "string" ? flags.email : undefined,
      typeof flags.password === "string" ? flags.password : undefined,
    );
  } else {
    token = await loginWithBrowser(baseUrl);
  }

  const user = await apiRequest<any>("/user", { baseUrl, token });
  const defaultStore = user?.default_store?.public_id || cfg.activeStore;
  saveConfig({
    baseUrl: baseUrl.replace(/\/+$/, ""),
    token,
    activeStore: defaultStore,
  });

  return {
    ok: true,
    baseUrl: baseUrl.replace(/\/+$/, ""),
    email: user?.email,
    activeStore: defaultStore,
  };
}

export async function handleLogout(): Promise<any> {
  const cfg = loadConfig();
  if (cfg.token) {
    try {
      await apiRequest("/logout", { method: "POST" });
    } catch {
      // Clear local credentials regardless of server state.
    }
  }
  clearToken();
  return { ok: true, message: "Signed out." };
}
