#!/usr/bin/env node
import { handleLogin, handleLogout } from "./auth.js";
import { apiRequest, CliError, requireStore } from "./client.js";
import { configPath, loadConfig, saveConfig } from "./config.js";
import { formatOutput } from "./format.js";

interface ParsedArgs {
  positionals: string[];
  flags: Record<string, string | boolean>;
  multiFlags: Record<string, string[]>;
}

function parseArgs(argv: string[]): ParsedArgs {
  const positionals: string[] = [];
  const flags: Record<string, string | boolean> = {};
  const multiFlags: Record<string, string[]> = {};

  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--") {
      positionals.push(...argv.slice(i + 1));
      break;
    }
    if (arg.startsWith("--")) {
      const eq = arg.indexOf("=");
      if (eq !== -1) {
        const key = arg.slice(2, eq);
        const value = arg.slice(eq + 1);
        flags[key] = value;
        (multiFlags[key] ??= []).push(value);
      } else {
        const key = arg.slice(2);
        const next = argv[i + 1];
        if (next !== undefined && !next.startsWith("--")) {
          flags[key] = next;
          (multiFlags[key] ??= []).push(next);
          i += 1;
        } else {
          flags[key] = true;
        }
      }
    } else if (arg === "-h") {
      flags.help = true;
    } else {
      positionals.push(arg);
    }
  }

  return { positionals, flags, multiFlags };
}

function parseJsonFlag(value: string | boolean | undefined, flagName: string): any {
  if (typeof value !== "string") {
    throw new CliError(`Missing JSON payload for --${flagName}.`);
  }
  try {
    return JSON.parse(value);
  } catch {
    throw new CliError(`Invalid JSON provided to --${flagName}.`);
  }
}

function flagString(flags: Record<string, string | boolean>, name: string): string | undefined {
  const v = flags[name];
  return typeof v === "string" ? v : undefined;
}

function flagList(multiFlags: Record<string, string[]>, name: string): string[] {
  return (multiFlags[name] ?? [])
    .flatMap((value) => value.split(","))
    .map((value) => value.trim())
    .filter(Boolean);
}

function printHelp(): void {
  console.log(`kasway - CLI for Kasway merchants and AI agents

Usage:
  kasway <command> [subcommand] [options]

Auth & Config:
  login [--base-url URL] [--email EMAIL --password PASS] [--api-key ksw_*]
  logout
  whoami
  config

Stores & Onboarding:
  stores list
  stores create --name NAME [--description DESC]
  stores get [STORE_ID]
  stores use <STORE_ID>
  stores setup get [--store ID]
  stores setup set --data JSON [--store ID]
  stores regional get [--store ID]
  stores regional set --policy fail_closed|allow_default_price [--countries US,ID] [--store ID]

Commerce:
  invoices list [--status STATUS] [--per-page N] [--store ID]
  invoices create --name ITEM --amount SOMPI [--qty N] [--external-id ID] [--store ID]
  invoices get <INVOICE_ID> [--store ID]
  invoices cancel <INVOICE_ID> [--store ID]
  links list [--store ID]
  links create --title TITLE --amount SOMPI [--country CODE] [--store ID]
  links enable <LINK_ID> [--store ID]
  links disable <LINK_ID> [--store ID]
  subscriptions plans|customers|list [--store ID]
  subscriptions pause|resume|cancel <SUB_ID> [--store ID]

Developer:
  api-keys list
  api-keys create --name NAME --scopes scope1,scope2
  api-keys rotate <KEY_ID>
  api-keys revoke <KEY_ID>
  oauth-clients list
  oauth-clients create --name NAME --redirect-uri URL [--redirect-uri URL...]
  oauth-clients get <CLIENT_ID>
  oauth-clients update <CLIENT_ID> [--name NAME] [--redirect-uri URL...]
  oauth-clients revoke <CLIENT_ID>
  webhooks list|events|deliveries [--store ID]
  webhooks create --url HTTPS_URL --events ev1,ev2 [--store ID]
  webhooks rotate-secret <ENDPOINT_ID> [--store ID]
  webhooks test <ENDPOINT_ID> [--store ID]
  webhooks replay <DELIVERY_ID> [--store ID]

Reference & Raw API:
  settings get
  settings set --confirmations N
  countries | currencies | networks | price
  request <METHOD> <PATH> [--data JSON]

Global options:
  --json       Output raw JSON (default is formatted human-readable output)
  --store ID   Override active store public_id
  --help, -h   Show this help message`);
}

async function run(): Promise<{ cmd: string; sub?: string; result: any } | null> {
  const { positionals, flags, multiFlags } = parseArgs(process.argv.slice(2));
  if (flags.help || positionals.length === 0) {
    printHelp();
    return null;
  }

  const [cmd, sub, arg1, arg2] = positionals;
  const wrap = (result: any) => ({ cmd, sub, result });
  const storeFlag = flagString(flags, "store");

  switch (cmd) {
    case "login":
      return wrap(await handleLogin(flags));
    case "logout":
      return wrap(await handleLogout());
    case "whoami":
      return wrap(await apiRequest("/user"));
    case "config": {
      const cfg = loadConfig();
      return wrap({
        configFile: configPath(),
        baseUrl: cfg.baseUrl,
        activeStore: cfg.activeStore ?? null,
        authenticated: Boolean(cfg.token),
      });
    }

    case "countries":
      return wrap(await apiRequest("/countries"));
    case "currencies":
      return wrap(await apiRequest("/currencies"));
    case "networks":
      return wrap(await apiRequest("/networks", { skipAuth: true }));
    case "price":
      return wrap(await apiRequest("/price", { skipAuth: true }));

    case "settings": {
      if (sub === "get" || !sub) return wrap(await apiRequest("/confirmation-policy"));
      if (sub === "set") {
        const confirmations = Number(flagString(flags, "confirmations"));
        if (!Number.isFinite(confirmations)) {
          throw new CliError("Provide --confirmations <number> (10–100000).");
        }
        return wrap(
          await apiRequest("/confirmation-policy", {
            method: "PUT",
            body: { default_confirmations: confirmations, overrides: [] },
          }),
        );
      }
      break;
    }

    case "stores": {
      if (sub === "list" || !sub) return wrap(await apiRequest("/stores"));
      if (sub === "create") {
        const name = flagString(flags, "name");
        if (!name) throw new CliError("Provide --name <store_name>.");
        const created = await apiRequest<any>("/stores", {
          method: "POST",
          body: { name, description: flagString(flags, "description") },
        });
        if (created?.public_id) {
          const cfg = loadConfig();
          saveConfig({ ...cfg, activeStore: created.public_id });
        }
        return wrap(created);
      }
      if (sub === "get") {
        return wrap(await apiRequest(`/stores/${requireStore(arg1 || storeFlag)}`));
      }
      if (sub === "use") {
        if (!arg1) throw new CliError("Provide store public_id: `kasway stores use <STORE_ID>`.");
        await apiRequest(`/stores/${arg1}`);
        const cfg = loadConfig();
        saveConfig({ ...cfg, activeStore: arg1 });
        return wrap({ ok: true, activeStore: arg1 });
      }
      if (sub === "setup") {
        const store = requireStore(storeFlag);
        if (arg1 === "get" || !arg1) return wrap(await apiRequest(`/stores/${store}/setup`));
        if (arg1 === "set") {
          return wrap(
            await apiRequest(`/stores/${store}/setup`, {
              method: "PUT",
              body: parseJsonFlag(flags.data, "data"),
            }),
          );
        }
      }
      if (sub === "regional") {
        const store = requireStore(storeFlag);
        if (arg1 === "get" || !arg1) return wrap(await apiRequest(`/stores/${store}/regional-pricing`));
        if (arg1 === "set") {
          const policy = flagString(flags, "policy") || "fail_closed";
          const countriesRaw = flagString(flags, "countries") || "";
          const sellable_countries = countriesRaw
            .split(",")
            .map((c) => c.trim().toUpperCase())
            .filter(Boolean);
          return wrap(
            await apiRequest(`/stores/${store}/regional-pricing`, {
              method: "PUT",
              body: { fallback_policy: policy, sellable_countries },
            }),
          );
        }
      }
      break;
    }

    case "invoices": {
      const store = requireStore(storeFlag);
      if (sub === "list" || !sub) {
        return wrap(
          await apiRequest(`/stores/${store}/invoices`, {
            query: {
              status: flagString(flags, "status"),
              per_page: flagString(flags, "per-page"),
            },
          }),
        );
      }
      if (sub === "create") {
        const name = flagString(flags, "name");
        const amount = Number(flagString(flags, "amount"));
        const qty = Number(flagString(flags, "qty") || "1");
        if (!name || !Number.isFinite(amount)) {
          throw new CliError("Provide --name <item> --amount <sompi>.");
        }
        return wrap(
          await apiRequest(`/stores/${store}/invoices`, {
            method: "POST",
            body: {
              external_id: flagString(flags, "external-id"),
              items: [{ name, quantity: qty, unit_amount: amount }],
            },
          }),
        );
      }
      if (sub === "get" && arg1) return wrap(await apiRequest(`/stores/${store}/invoices/${arg1}`));
      if (sub === "cancel" && arg1) {
        return wrap(await apiRequest(`/stores/${store}/invoices/${arg1}`, { method: "DELETE" }));
      }
      break;
    }

    case "links": {
      const store = requireStore(storeFlag);
      if (sub === "list" || !sub) return wrap(await apiRequest(`/stores/${store}/payment-links`));
      if (sub === "create") {
        const title = flagString(flags, "title");
        const amount = Number(flagString(flags, "amount"));
        if (!title || !Number.isFinite(amount)) {
          throw new CliError("Provide --title <title> --amount <sompi>.");
        }
        return wrap(
          await apiRequest(`/stores/${store}/payment-links`, {
            method: "POST",
            body: {
              title,
              amount,
              country_code: flagString(flags, "country")?.toUpperCase(),
            },
          }),
        );
      }
      if ((sub === "enable" || sub === "disable") && arg1) {
        return wrap(
          await apiRequest(`/stores/${store}/payment-links/${arg1}`, {
            method: "PUT",
            body: { status: sub === "enable" ? "active" : "disabled" },
          }),
        );
      }
      break;
    }

    case "subscriptions": {
      const store = requireStore(storeFlag);
      if (sub === "plans") return wrap(await apiRequest(`/stores/${store}/subscription-plans`));
      if (sub === "customers") return wrap(await apiRequest(`/stores/${store}/subscription-customers`));
      if (sub === "list" || !sub) return wrap(await apiRequest(`/stores/${store}/subscriptions`));
      if ((sub === "pause" || sub === "resume" || sub === "cancel") && arg1) {
        const status = sub === "resume" ? "active" : sub === "pause" ? "paused" : "cancelled";
        return wrap(
          await apiRequest(`/stores/${store}/subscriptions/${arg1}`, {
            method: "PUT",
            body: { status },
          }),
        );
      }
      break;
    }

    case "api-keys": {
      if (sub === "list" || !sub) return wrap(await apiRequest("/api-keys"));
      if (sub === "create") {
        const name = flagString(flags, "name");
        const scopesRaw = flagString(flags, "scopes") || "";
        const scopes = scopesRaw
          .split(",")
          .map((s) => s.trim())
          .filter(Boolean);
        if (!name || scopes.length === 0) {
          throw new CliError("Provide --name <name> --scopes <scope1,scope2>.");
        }
        return wrap(await apiRequest("/api-keys", { method: "POST", body: { name, scopes } }));
      }
      if (sub === "rotate" && arg1) {
        return wrap(await apiRequest(`/api-keys/${arg1}/rotation`, { method: "POST" }));
      }
      if (sub === "revoke" && arg1) {
        return wrap(await apiRequest(`/api-keys/${arg1}`, { method: "DELETE" }));
      }
      break;
    }

    case "oauth-clients": {
      if (sub === "list" || !sub) return wrap(await apiRequest("/oauth-clients"));
      if (sub === "create") {
        const name = flagString(flags, "name");
        const redirect_uris = flagList(multiFlags, "redirect-uri");
        if (!name || redirect_uris.length === 0) {
          throw new CliError("Provide --name <name> --redirect-uri <url>.");
        }
        return wrap(
          await apiRequest("/oauth-clients", {
            method: "POST",
            body: { name, redirect_uris },
          }),
        );
      }
      if (sub === "get" && arg1) {
        return wrap(await apiRequest(`/oauth-clients/${arg1}`));
      }
      if (sub === "update" && arg1) {
        const body: Record<string, unknown> = {};
        const name = flagString(flags, "name");
        const redirect_uris = flagList(multiFlags, "redirect-uri");
        if (name) body.name = name;
        if (redirect_uris.length > 0) body.redirect_uris = redirect_uris;
        if (Object.keys(body).length === 0) {
          throw new CliError("Provide --name <name> and/or --redirect-uri <url>.");
        }
        return wrap(
          await apiRequest(`/oauth-clients/${arg1}`, {
            method: "PUT",
            body,
          }),
        );
      }
      if (sub === "revoke" && arg1) {
        return wrap(await apiRequest(`/oauth-clients/${arg1}`, { method: "DELETE" }));
      }
      break;
    }

    case "webhooks": {
      const store = requireStore(storeFlag);
      if (sub === "list" || !sub) return wrap(await apiRequest(`/stores/${store}/webhook-endpoints`));
      if (sub === "events") return wrap(await apiRequest(`/stores/${store}/webhook-events`));
      if (sub === "deliveries") return wrap(await apiRequest(`/stores/${store}/webhook-deliveries`));
      if (sub === "create") {
        const url = flagString(flags, "url");
        const eventsRaw = flagString(flags, "events") || "";
        const events = eventsRaw
          .split(",")
          .map((e) => e.trim())
          .filter(Boolean);
        if (!url || events.length === 0) {
          throw new CliError("Provide --url <https_url> --events <ev1,ev2>.");
        }
        return wrap(
          await apiRequest(`/stores/${store}/webhook-endpoints`, {
            method: "POST",
            body: { url, events },
          }),
        );
      }
      if (sub === "rotate-secret" && arg1) {
        return wrap(
          await apiRequest(`/stores/${store}/webhook-endpoints/${arg1}/secret`, { method: "POST" }),
        );
      }
      if (sub === "test" && arg1) {
        return wrap(
          await apiRequest(`/stores/${store}/webhook-endpoints/${arg1}/test-events`, { method: "POST" }),
        );
      }
      if (sub === "replay" && arg1) {
        return wrap(
          await apiRequest(`/stores/${store}/webhook-deliveries/${arg1}/replays`, { method: "POST" }),
        );
      }
      break;
    }

    case "request": {
      if (!sub || !arg1) {
        throw new CliError("Usage: kasway request <METHOD> <PATH> [--data JSON]");
      }
      const body = flags.data !== undefined ? parseJsonFlag(flags.data, "data") : undefined;
      return wrap(await apiRequest(arg1, { method: sub.toUpperCase(), body }));
    }
  }

  throw new CliError(`Unknown command: ${positionals.join(" ")}. Run \`kasway --help\`.`);
}

const wantsJson = process.argv.includes("--json");

run()
  .then((payload) => {
    if (payload === null) return;
    if (wantsJson) {
      console.log(JSON.stringify(payload.result ?? { ok: true }, null, 2));
      return;
    }
    const formatted = formatOutput(payload.cmd, payload.sub, payload.result);
    if (formatted) console.log(formatted);
  })
  .catch((err) => {
    const message = err instanceof Error ? err.message : String(err);
    const status = err instanceof CliError ? err.status : undefined;
    if (wantsJson) {
      console.error(JSON.stringify({ error: message, ...(status ? { status } : {}) }));
    } else {
      console.error(`Error${status ? ` (${status})` : ""}: ${message}`);
    }
    process.exit(1);
  });
