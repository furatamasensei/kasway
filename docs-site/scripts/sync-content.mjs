import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const docsRoot = path.resolve(__dirname, "..");
const repoRoot = path.resolve(docsRoot, "..");

for (const locale of ["en", "id"]) {
  const src = path.join(repoRoot, "content", locale);
  const dst = path.join(docsRoot, "content", locale);
  fs.rmSync(dst, { recursive: true, force: true });
  fs.mkdirSync(path.dirname(dst), { recursive: true });
  fs.cpSync(src, dst, { recursive: true });

  // API reference is served by Scalar at https://api-sandbox.kasway.xyz/docs, not embedded in Docus.
  fs.rmSync(path.join(dst, "4.reference"), { recursive: true, force: true });

  // Rewrite links pointing to /en/reference* or /id/reference* to Scalar.
  const rewriteLinks = (dir) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) rewriteLinks(full);
      else if (entry.name.endsWith(".md")) {
        const raw = fs.readFileSync(full, "utf8");
        const updated = raw.replace(
          /\]\(\/(?:en|id)?\/?reference(?:\/[^)]*)?\)/g,
          "](https://api-sandbox.kasway.xyz/docs)",
        );
        if (updated !== raw) fs.writeFileSync(full, updated, "utf8");
      }
    }
  };
  rewriteLinks(dst);

  const landingPath = path.join(dst, "index.md");
  if (!fs.existsSync(landingPath)) {
    const landing =
      locale === "en"
        ? `---
title: Kasway Docs
description: Non-custodial commerce payments on Kaspa powered by KPR-1 intents and covenants.
---

# Kasway Docs

Non-custodial commerce payments on Kaspa powered by KPR-1 payment intents and covenant-only settlement.

- [Getting Started](/en/getting-started/introduction)
- [Payments & KPR-1](/en/payments/what-is-kpr1)
- [Operations & Webhooks](/en/operations/webhooks-and-settlement)
- [API Reference (Scalar)](https://api-sandbox.kasway.xyz/docs)
`
        : `---
title: Dokumentasi Kasway
description: Pembayaran commerce non-custodial di Kaspa menggunakan KPR-1 intent dan covenant.
---

# Dokumentasi Kasway

Pembayaran commerce non-custodial di Kaspa menggunakan KPR-1 payment intent dan settlement berbasis covenant.

- [Mulai](/id/getting-started/introduction)
- [Pembayaran & KPR-1](/id/payments/what-is-kpr1)
- [Operasional & Webhook](/id/operations/webhooks-and-settlement)
- [Referensi API (Scalar)](https://api-sandbox.kasway.xyz/docs)
`;
    fs.writeFileSync(landingPath, landing, "utf8");
  }
}

console.log("Synced content/en and content/id into docs-site/content/");
