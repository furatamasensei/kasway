function cell(value: unknown): string {
  if (value === null || value === undefined || value === "") return "-";
  if (typeof value === "boolean") return value ? "yes" : "no";
  if (Array.isArray(value)) return value.join(", ") || "-";
  if (typeof value === "object") return JSON.stringify(value);
  return String(value);
}

function listFrom(data: any): Array<Record<string, any>> | null {
  if (Array.isArray(data)) return data;
  if (Array.isArray(data?.data)) return data.data;
  return null;
}

export function formatTable(headers: string[], rows: Array<Array<unknown>>): string {
  if (rows.length === 0) return "No records found.";
  const strRows = rows.map((row) => row.map(cell));
  const widths = headers.map((h, i) =>
    Math.max(h.length, ...strRows.map((r) => (r[i] ?? "").length)),
  );
  const pad = (s: string, w: number) => s.padEnd(w, " ");
  const head = headers.map((h, i) => pad(h.toUpperCase(), widths[i])).join("  ");
  const sep = widths.map((w) => "-".repeat(w)).join("  ");
  const body = strRows.map((r) => r.map((v, i) => pad(v, widths[i])).join("  "));
  return [head, sep, ...body].join("\n");
}

export function formatKeyValue(entries: Array<[string, unknown]>): string {
  const width = Math.max(0, ...entries.map(([k]) => k.length));
  return entries.map(([k, v]) => `${k.padEnd(width, " ")}  ${cell(v)}`).join("\n");
}

function shortDate(value: unknown): string {
  if (typeof value !== "string" || !value) return "-";
  return value.replace("T", " ").replace(/\.\d+Z$/, " UTC").replace(/Z$/, " UTC");
}

export function formatOutput(cmd: string, sub: string | undefined, result: any): string {
  if (result === undefined) return "Done.";
  if (result === null) return "";

  if (cmd === "login") {
    return [
      "Signed in to Kasway CLI.",
      formatKeyValue([
        ["Email", result.email],
        ["Base URL", result.baseUrl],
        ["Active Store", result.activeStore ?? "none"],
      ]),
    ].join("\n\n");
  }

  if (cmd === "logout") {
    return "Signed out.";
  }

  if (cmd === "config") {
    return formatKeyValue([
      ["Config File", result.configFile],
      ["Base URL", result.baseUrl],
      ["Authenticated", result.authenticated ? "yes" : "no"],
      ["Active Store", result.activeStore ?? "none"],
    ]);
  }

  if (cmd === "whoami") {
    return formatKeyValue([
      ["Name", result.name],
      ["Email", result.email],
      ["Onboarded", result.onboarded],
      ["Default Store", result.default_store?.public_id ?? "none"],
    ]);
  }

  if (cmd === "countries" || cmd === "currencies") {
    const items = listFrom(result) ?? [];
    if (cmd === "countries") {
      return formatTable(
        ["Code", "Country"],
        items.map((c) => [c.code, c.name]),
      );
    }
    return formatTable(
      ["Code", "Name", "Symbol", "Kind"],
      items.map((c) => [c.code, c.name, c.symbol, c.kind]),
    );
  }

  if (cmd === "stores") {
    if (sub === "list" || !sub) {
      const items = listFrom(result) ?? [];
      return formatTable(
        ["ID", "Name", "Status", "Description"],
        items.map((s) => [s.public_id ?? s.id, s.name, s.status, s.description]),
      );
    }
    if (sub === "use") {
      return `Active store set to ${result.activeStore}.`;
    }
    if (sub === "setup") {
      const entries: Array<[string, unknown]> = [
        ["Main Address", result.main_address],
        ["Tax Enabled", result.tax_enabled],
        ["Tax Address", result.tax_address],
        ["Tax Percent", result.tax_percentage],
        ["Splits Enabled", result.split_enabled],
        ["Splits Count", Array.isArray(result.splits) ? result.splits.length : 0],
        ["Redirect URL", result.redirect_url],
        ["Webhook URL", result.webhook_url],
        ["Commitment", result.config_commitment],
      ];
      return formatKeyValue(entries);
    }
    if (sub === "regional") {
      return formatKeyValue([
        ["Fallback Policy", result.fallback_policy],
        ["Sellable Countries", result.sellable_countries],
      ]);
    }
    return formatKeyValue([
      ["ID", result.public_id ?? result.id],
      ["Name", result.name],
      ["Slug", result.slug],
      ["Status", result.status],
      ["Description", result.description],
    ]);
  }

  if (cmd === "invoices") {
    if (sub === "list" || !sub) {
      const items = listFrom(result) ?? [];
      return formatTable(
        ["ID", "Status", "Amount (sompi)", "External ID", "Created"],
        items.map((inv) => [
          inv.public_id ?? inv.id,
          inv.status,
          inv.total_amount ?? inv.amount,
          inv.external_id,
          shortDate(inv.created_at),
        ]),
      );
    }
    if (sub === "cancel") return "Invoice cancelled.";
    return formatKeyValue([
      ["ID", result.public_id ?? result.id],
      ["Status", result.status],
      ["Amount (sompi)", result.total_amount ?? result.amount],
      ["External ID", result.external_id],
      ["Expires", shortDate(result.expires_at)],
      ["Created", shortDate(result.created_at)],
    ]);
  }

  if (cmd === "links") {
    if (sub === "list" || !sub) {
      const items = listFrom(result) ?? [];
      return formatTable(
        ["ID", "Title", "Amount (sompi)", "Status"],
        items.map((l) => [l.public_id ?? l.id, l.title, l.amount, l.status]),
      );
    }
    return formatKeyValue([
      ["ID", result.public_id ?? result.id],
      ["Title", result.title],
      ["Amount (sompi)", result.amount],
      ["Status", result.status],
    ]);
  }

  if (cmd === "subscriptions") {
    const items = listFrom(result);
    if (items) {
      if (sub === "plans") {
        return formatTable(
          ["ID", "Name", "Amount (sompi)", "Interval", "Status"],
          items.map((p) => [p.public_id ?? p.id, p.name, p.amount, p.interval, p.status]),
        );
      }
      if (sub === "customers") {
        return formatTable(
          ["ID", "Name", "Email"],
          items.map((c) => [c.public_id ?? c.id, c.name, c.email]),
        );
      }
      return formatTable(
        ["ID", "Customer", "Status", "Created"],
        items.map((s) => [
          s.public_id ?? s.id,
          s.customer?.email ?? s.customer?.name,
          s.status,
          shortDate(s.created_at),
        ]),
      );
    }
    return formatKeyValue([
      ["ID", result.public_id ?? result.id],
      ["Status", result.status],
    ]);
  }

  if (cmd === "api-keys") {
    if (sub === "list" || !sub) {
      const items = listFrom(result) ?? [];
      return formatTable(
        ["ID", "Name", "Prefix", "Status", "Last Used"],
        items.map((k) => [
          k.id,
          k.name,
          k.prefix,
          k.revoked_at ? "revoked" : "active",
          shortDate(k.last_used_at),
        ]),
      );
    }
    if (sub === "revoke") return "API key revoked.";
    const lines = [
      formatKeyValue([
        ["ID", result.id],
        ["Name", result.name],
        ["Prefix", result.prefix],
        ["Scopes", result.scopes],
      ]),
    ];
    if (result.plain_text) {
      lines.push(
        "",
        "Secret (copy now — shown only once):",
        result.plain_text,
      );
    }
    return lines.join("\n");
  }

  if (cmd === "oauth-clients") {
    if (sub === "list" || !sub) {
      const items = listFrom(result) ?? [];
      return formatTable(
        ["Client ID", "Name", "Redirect URIs", "Status"],
        items.map((c) => [
          c.client_id,
          c.name,
          c.redirect_uris,
          c.revoked_at ? "revoked" : "active",
        ]),
      );
    }
    if (sub === "revoke") return "OAuth client revoked.";
    return formatKeyValue([
      ["Client ID", result.client_id],
      ["Name", result.name],
      ["Redirect URIs", result.redirect_uris],
      ["Status", result.revoked_at ? "revoked" : "active"],
      ["Created", shortDate(result.created_at)],
    ]);
  }

  if (cmd === "webhooks") {
    if (sub === "list" || !sub) {
      const items = listFrom(result) ?? [];
      return formatTable(
        ["ID", "URL", "Events", "Paused"],
        items.map((w) => [w.public_id ?? w.id, w.url, w.events, w.paused]),
      );
    }
    if (sub === "events") {
      const items = listFrom(result) ?? [];
      return formatTable(
        ["ID", "Event", "Created"],
        items.map((e) => [e.public_id ?? e.id, e.event_type ?? e.type, shortDate(e.created_at)]),
      );
    }
    if (sub === "deliveries") {
      const items = listFrom(result) ?? [];
      return formatTable(
        ["ID", "Status", "HTTP", "Created"],
        items.map((d) => [d.public_id ?? d.id, d.status, d.response_status, shortDate(d.created_at)]),
      );
    }
    if (sub === "test") return "Test webhook event queued.";
    if (sub === "replay") return "Webhook delivery replay queued.";
    const lines = [
      formatKeyValue([
        ["ID", result.public_id ?? result.id],
        ["URL", result.url],
        ["Events", result.events],
      ]),
    ];
    if (result.secret) {
      lines.push("", "Signing secret (copy now — shown only once):", result.secret);
    }
    return lines.join("\n");
  }

  if (cmd === "settings") {
    return formatKeyValue([
      ["Default Confirmations", result.default_confirmations],
      ["Overrides", Array.isArray(result.overrides) ? result.overrides.length : 0],
    ]);
  }

  const list = listFrom(result);
  if (list) {
    if (list.length === 0) return "No records found.";
    const keys = Object.keys(list[0]).slice(0, 6);
    return formatTable(
      keys,
      list.map((item) => keys.map((k) => item[k])),
    );
  }

  if (typeof result === "object") {
    return formatKeyValue(Object.entries(result));
  }

  return String(result);
}
