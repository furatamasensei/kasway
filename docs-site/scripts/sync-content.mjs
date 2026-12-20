import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const docsRoot = path.resolve(__dirname, "..");
const repoRoot = path.resolve(docsRoot, "..");
const contentRoot = path.join(repoRoot, "content");
const outRoot = path.join(docsRoot, "src");

function splitOrderPrefix(name) {
  const m = /^(\d+)\.(.+)$/.exec(name);
  if (m) return [Number(m[1]), m[2]];
  return [9999, name];
}

function humanize(slug) {
  return slug
    .split("-")
    .filter(Boolean)
    .map((p) => p[0].toUpperCase() + p.slice(1))
    .join(" ");
}

function parseFrontmatter(raw) {
  const normalized = raw.replace(/\r\n/g, "\n");
  if (!normalized.startsWith("---\n")) return [{}, normalized];
  const end = normalized.indexOf("\n---\n", 4);
  if (end === -1) return [{}, normalized];
  const header = normalized.slice(4, end);
  const body = normalized.slice(end + 5);
  const meta = {};
  for (const line of header.split("\n")) {
    const idx = line.indexOf(":");
    if (idx === -1) continue;
    const key = line.slice(0, idx).trim();
    const val = line.slice(idx + 1).trim().replace(/^['"]|['"]$/g, "");
    if (key && !key.startsWith("-")) meta[key] = val;
  }
  return [meta, body];
}

function convertMdcToVitePress(body, locale) {
  const lines = body.split("\n");
  const out = [];
  let inContainer = false;

  for (const line of lines) {
    const openMatch = /^::(callout|alert|note|tip|warning)(?:\{([^}]*)\})?\s*$/.exec(line.trim());
    if (openMatch && !inContainer) {
      const attrs = openMatch[2] ?? "";
      let kind = "info";
      if (/warning|amber|orange/i.test(attrs) || openMatch[1] === "warning") kind = "warning";
      else if (/danger|error|red/i.test(attrs)) kind = "danger";
      else if (/primary|tip|green|success/i.test(attrs) || openMatch[1] === "tip") kind = "tip";
      out.push(`::: ${kind}`);
      inContainer = true;
      continue;
    }
    if (line.trim() === "::" && inContainer) {
      out.push(":::");
      inContainer = false;
      continue;
    }
    // Rewrite internal docs links to include locale prefix (and trailing slash for section index)
    out.push(
      line.replace(
        /\]\(\/(getting-started|payments|operations|reference)(\/[^)]*)?\)/g,
        (_, section, rest) => `](/${locale}/${section}${rest ?? "/"})`,
      ),
    );
  }
  if (inContainer) out.push(":::");
  return out.join("\n");
}

function syncLocale(locale) {
  const srcLocaleDir = path.join(contentRoot, locale);
  const dstLocaleDir = path.join(outRoot, locale);
  fs.rmSync(dstLocaleDir, { recursive: true, force: true });
  fs.mkdirSync(dstLocaleDir, { recursive: true });

  const sections = fs
    .readdirSync(srcLocaleDir, { withFileTypes: true })
    .filter((d) => d.isDirectory())
    .map((d) => {
      const [order, key] = splitOrderPrefix(d.name);
      return { order, key, dirName: d.name };
    })
    .sort((a, b) => a.order - b.order || a.key.localeCompare(b.key));

  const sidebar = [];

  for (const sec of sections) {
    const srcSecDir = path.join(srcLocaleDir, sec.dirName);
    const dstSecDir = path.join(dstLocaleDir, sec.key);
    fs.mkdirSync(dstSecDir, { recursive: true });

    let sectionTitle = humanize(sec.key);
    const indexPath = path.join(srcSecDir, "index.md");
    if (fs.existsSync(indexPath)) {
      const raw = fs.readFileSync(indexPath, "utf8");
      const [meta, body] = parseFrontmatter(raw);
      if (meta.title) sectionTitle = meta.title;
      const converted = convertMdcToVitePress(body, locale);
      const fm = [
        "---",
        `title: ${JSON.stringify(sectionTitle)}`,
        meta.description ? `description: ${JSON.stringify(meta.description)}` : null,
        "---",
        "",
      ]
        .filter((x) => x !== null)
        .join("\n");
      fs.writeFileSync(path.join(dstSecDir, "index.md"), `${fm}# ${sectionTitle}\n\n${converted}\n`, "utf8");
    }

    const files = fs
      .readdirSync(srcSecDir, { withFileTypes: true })
      .filter((f) => f.isFile() && f.name.endsWith(".md") && f.name !== "index.md")
      .map((f) => {
        const stem = f.name.replace(/\.md$/, "");
        const [order, slug] = splitOrderPrefix(stem);
        return { order, slug, fileName: f.name };
      })
      .sort((a, b) => a.order - b.order || a.slug.localeCompare(b.slug));

    const items = [];
    for (const file of files) {
      const raw = fs.readFileSync(path.join(srcSecDir, file.fileName), "utf8");
      const [meta, body] = parseFrontmatter(raw);
      const title = meta.title ?? humanize(file.slug);
      const converted = convertMdcToVitePress(body, locale);
      const fm = [
        "---",
        `title: ${JSON.stringify(title)}`,
        meta.description ? `description: ${JSON.stringify(meta.description)}` : null,
        "---",
        "",
      ]
        .filter((x) => x !== null)
        .join("\n");
      const hasH1 = /^\s*#\s+/.test(converted);
      const heading = hasH1 ? "" : `# ${title}\n\n`;
      fs.writeFileSync(path.join(dstSecDir, `${file.slug}.md`), `${fm}${heading}${converted}\n`, "utf8");
      items.push({ text: title, link: `/${locale}/${sec.key}/${file.slug}` });
    }

    if (items.length > 0) {
      sidebar.push({ text: sectionTitle, items });
    }
  }

  return sidebar;
}

const sidebars = {
  "/en/": syncLocale("en"),
  "/id/": syncLocale("id"),
};

const generatedPath = path.join(outRoot, ".vitepress", "sidebar.generated.json");
fs.mkdirSync(path.dirname(generatedPath), { recursive: true });
fs.writeFileSync(generatedPath, JSON.stringify(sidebars, null, 2), "utf8");
console.log(
  `Synced VitePress content: en=${sidebars["/en/"].reduce((a, s) => a + s.items.length, 0)} pages, id=${sidebars["/id/"].reduce((a, s) => a + s.items.length, 0)} pages.`,
);
