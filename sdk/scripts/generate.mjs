import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { ENDPOINT_DOCS } from "./doc-notes.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, "..", "..");
const specPath = path.join(repoRoot, "resources", "openapi.json");
const spec = JSON.parse(fs.readFileSync(specPath, "utf8"));

const components = spec.components ?? {};
const schemas = components.schemas ?? {};
const paramDefs = components.parameters ?? {};

const HTTP_METHODS = new Set(["get", "post", "put", "patch", "delete", "head", "options"]);

const tagDescriptions = new Map(
  (spec.tags ?? []).map((t) => [t.name, t.description ?? ""]),
);

function authLabel(security) {
  if (!Array.isArray(security) || security.length === 0) return "Public (no auth required)";
  const schemes = new Set();
  for (const req of security) {
    for (const k of Object.keys(req ?? {})) schemes.add(k);
  }
  if (schemes.has("bearerAuth")) return "Requires bearer token (`Authorization: Bearer <token>`)";
  if (schemes.has("internalToken")) return "Requires internal token (`x-internal-api-token`)";
  return `Auth: ${[...schemes].join(", ")}`;
}

function responsesSummary(responses) {
  if (!responses || typeof responses !== "object") return "";
  return Object.entries(responses)
    .map(([code, r]) => (r?.description ? `${code}: ${r.description}` : code))
    .join("; ");
}

function docLines(op) {
  const key = `${op.method} ${op.path}`;
  const note = ENDPOINT_DOCS[key];
  if (!note) {
    throw new Error(`Missing ENDPOINT_DOCS entry for ${key}`);
  }
  const lines = [
    `${op.summary}.`,
    "",
    `This function allows you to ${note.does}.`,
    "",
    `Use it when ${note.when}.`,
    "",
    `Endpoint: \`${op.method} ${op.path}\` | ${authLabel(op.security)}.`,
  ];
  const resp = responsesSummary(op.responses);
  if (resp) lines.push(`Responses: ${resp}.`);
  return lines;
}

function sanitizeDoc(text) {
  return String(text ?? "").replace(/\s+/g, " ").replace(/\*\//g, "* /").trim();
}

function resolveRef(obj) {
  if (!obj || typeof obj !== "object" || !obj.$ref) return obj;
  const parts = obj.$ref.replace(/^#\//, "").split("/");
  let cur = spec;
  for (const part of parts) cur = cur?.[part];
  return cur ?? obj;
}

function wordsOf(str) {
  return String(str)
    .replace(/([a-z0-9])([A-Z])/g, "$1 $2")
    .split(/[^a-zA-Z0-9]+/)
    .map((w) => w.trim().toLowerCase())
    .filter(Boolean);
}

function toCamel(str) {
  const ws = wordsOf(str);
  if (ws.length === 0) return "value";
  return ws[0] + ws.slice(1).map((w) => w[0].toUpperCase() + w.slice(1)).join("");
}

function toPascal(str) {
  const ws = wordsOf(str);
  if (ws.length === 0) return "Value";
  return ws.map((w) => w[0].toUpperCase() + w.slice(1)).join("");
}

function toSnake(str) {
  const ws = wordsOf(str);
  return ws.length === 0 ? "value" : ws.join("_");
}

function safeIdent(name, reserved) {
  return reserved.has(name) ? `${name}_` : name;
}

const TS_RESERVED = new Set(["default", "delete", "class", "function", "return", "switch", "case", "new", "void", "enum", "import", "export", "public", "private", "protected", "static", "type", "interface"]);
const GO_RESERVED = new Set(["default", "type", "func", "map", "range", "select", "case", "switch", "return", "interface", "struct", "package", "import", "var", "const"]);
const DART_RESERVED = new Set(["default", "class", "switch", "case", "return", "void", "enum", "import", "export", "final", "const", "var", "new", "is", "in", "as", "with", "extends", "implements"]);
const RUST_RESERVED = new Set(["type", "match", "ref", "mod", "fn", "struct", "enum", "impl", "use", "pub", "crate", "self", "super", "in", "as", "loop", "move", "return", "async", "await", "where", "const", "static", "mut", "let", "if", "else", "for", "while", "break", "continue"]);

function rustIdent(name) {
  const s = toSnake(name);
  if (RUST_RESERVED.has(s)) return `r#${s}`;
  return /^[0-9]/.test(s) ? `_${s}` : s;
}

function makeMethodStem(method, routePath) {
  const segments = routePath
    .split("/")
    .filter(Boolean)
    .map((seg) => {
      if (seg.startsWith("{") && seg.endsWith("}")) {
        return `by_${seg.slice(1, -1)}`;
      }
      return seg.replace(/\./g, "_");
    });
  const prefix = method.toLowerCase();
  return [prefix, ...segments].join("_");
}

function collectOperations() {
  const byTag = new Map();
  let opCount = 0;

  for (const [routePath, pathItem] of Object.entries(spec.paths ?? {})) {
    const sharedParams = (pathItem.parameters ?? []).map(resolveRef);
    for (const [method, op] of Object.entries(pathItem)) {
      if (!HTTP_METHODS.has(method.toLowerCase())) continue;
      opCount++;
      const tag = op.tags?.[0] ?? "Public";
      const rawParams = [...sharedParams, ...(op.parameters ?? []).map(resolveRef)];
      const seenParams = new Set();
      const pathParams = [];
      const queryParams = [];
      for (const p of rawParams) {
        if (!p || !p.name || !p.in) continue;
        const key = `${p.in}:${p.name}`;
        if (seenParams.has(key)) continue;
        seenParams.add(key);
        const param = {
          name: p.name,
          in: p.in,
          required: Boolean(p.required),
          schema: p.schema ? resolveRef(p.schema) : { type: "string" },
          description: p.description ?? "",
        };
        if (p.in === "path") pathParams.push(param);
        else if (p.in === "query") queryParams.push(param);
      }

      const stem = makeMethodStem(method, routePath);
      const entry = {
        tag,
        method: method.toUpperCase(),
        path: routePath,
        summary: op.summary ?? `${method.toUpperCase()} ${routePath}`,
        description: op.description ?? "",
        security: op.security ?? [],
        responses: op.responses ?? {},
        stem,
        pathParams,
        queryParams,
        hasBody: Boolean(op.requestBody),
      };
      if (!byTag.has(tag)) byTag.set(tag, []);
      byTag.get(tag).push(entry);
    }
  }

  // Ensure unique method stems within each tag
  for (const [tag, ops] of byTag.entries()) {
    ops.sort((a, b) => a.stem.localeCompare(b.stem));
    const counts = new Map();
    for (const op of ops) {
      const n = (counts.get(op.stem) ?? 0) + 1;
      counts.set(op.stem, n);
      if (n > 1) op.stem = `${op.stem}_${n}`;
    }
  }

  return {
    tags: [...byTag.keys()].sort(),
    byTag,
    pathCount: Object.keys(spec.paths ?? {}).length,
    opCount,
    schemaCount: Object.keys(schemas).length,
  };
}

function schemaType(s) {
  if (!s) return { kind: "any" };
  if (s.$ref) return { kind: "ref", name: s.$ref.split("/").pop() };
  if (Array.isArray(s.type)) {
    const nonNull = s.type.filter((t) => t !== "null");
    const nullable = s.type.includes("null");
    const inner = nonNull.length === 1 ? schemaType({ ...s, type: nonNull[0] }) : { kind: "any" };
    return { ...inner, nullable };
  }
  if (Array.isArray(s.enum) && s.type === "string") {
    return { kind: "enum", values: s.enum };
  }
  switch (s.type) {
    case "string":
      return { kind: "string" };
    case "integer":
      return { kind: "integer" };
    case "number":
      return { kind: "number" };
    case "boolean":
      return { kind: "boolean" };
    case "array":
      return { kind: "array", items: schemaType(s.items) };
    case "object":
      return { kind: "object", properties: s.properties ?? {}, required: new Set(s.required ?? []) };
    default:
      return { kind: "any" };
  }
}

function writeFile(relPath, content) {
  const full = path.join(repoRoot, relPath);
  fs.mkdirSync(path.dirname(full), { recursive: true });
  fs.writeFileSync(full, content, "utf8");
}

// ---------------------------------------------------------------------------
// TypeScript generator
// ---------------------------------------------------------------------------
function tsType(s) {
  const t = schemaType(s);
  let base;
  switch (t.kind) {
    case "ref": base = toPascal(t.name); break;
    case "enum": base = t.values.map((v) => JSON.stringify(v)).join(" | "); break;
    case "string": base = "string"; break;
    case "integer":
    case "number": base = "number"; break;
    case "boolean": base = "boolean"; break;
    case "array": base = `${tsType(s.items)}[]`; break;
    case "object": base = "Record<string, unknown>"; break;
    default: base = "unknown"; break;
  }
  return t.nullable ? `${base} | null` : base;
}

function generateTS(data) {
  const lines = [
    "// Code generated by sdk/scripts/generate.mjs from resources/openapi.json. DO NOT EDIT.",
    "",
    'import type { KaswayClient, RequestOptions } from "./client.ts";',
    "",
    "export type QueryValue = string | number | boolean | null | undefined;",
    "export type QueryParams = Record<string, QueryValue>;",
    "",
  ];

  for (const [name, raw] of Object.entries(schemas)) {
    const tName = toPascal(name);
    const t = schemaType(raw);
    if (raw.description) {
      lines.push(`/** ${sanitizeDoc(raw.description)} */`);
    }
    if (t.kind === "enum") {
      lines.push(`export type ${tName} = ${t.values.map((v) => JSON.stringify(v)).join(" | ")};`);
      lines.push("");
    } else if (t.kind === "object" && Object.keys(t.properties).length > 0) {
      lines.push(`export interface ${tName} {`);
      for (const [prop, propSchema] of Object.entries(t.properties)) {
        const opt = t.required.has(prop) ? "" : "?";
        if (propSchema?.description) {
          lines.push(`  /** ${sanitizeDoc(propSchema.description)} */`);
        }
        lines.push(`  ${JSON.stringify(prop)}${opt}: ${tsType(propSchema)};`);
      }
      lines.push("}");
      lines.push("");
    } else if (t.kind === "array") {
      lines.push(`export type ${tName} = ${tsType(raw.items)}[];`);
      lines.push("");
    } else {
      lines.push(`export type ${tName} = ${tsType(raw)};`);
      lines.push("");
    }
  }

  lines.push("export interface KaswayEndpoints {");
  for (const tag of data.tags) {
    const desc = tagDescriptions.get(tag);
    if (desc) lines.push(`  /** ${sanitizeDoc(desc)}. */`);
    lines.push(`  ${toCamel(tag)}: ${toPascal(tag)}Api;`);
  }
  lines.push("}");
  lines.push("");

  for (const tag of data.tags) {
    const iface = `${toPascal(tag)}Api`;
    const desc = tagDescriptions.get(tag);
    if (desc) lines.push(`/** ${sanitizeDoc(desc)}. */`);
    lines.push(`export interface ${iface} {`);
    for (const op of data.byTag.get(tag)) {
      const mName = safeIdent(toCamel(op.stem), TS_RESERVED);
      const args = [];
      for (const p of op.pathParams) {
        args.push(`${safeIdent(toCamel(p.name), TS_RESERVED)}: string`);
      }
      if (op.hasBody) args.push("body?: unknown");
      if (op.queryParams.length > 0) args.push("query?: QueryParams");
      args.push("options?: RequestOptions");
      lines.push("  /**");
      for (const dl of docLines(op)) lines.push(dl === "" ? "   *" : `   * ${sanitizeDoc(dl)}`);
      lines.push("   */");
      lines.push(`  ${mName}<T = unknown>(${args.join(", ")}): Promise<T>;`);
    }
    lines.push("}");
    lines.push("");
  }

  lines.push("export function createEndpoints(client: KaswayClient): KaswayEndpoints {");
  lines.push("  return {");
  for (const tag of data.tags) {
    lines.push(`    ${toCamel(tag)}: {`);
    for (const op of data.byTag.get(tag)) {
      const mName = safeIdent(toCamel(op.stem), TS_RESERVED);
      const args = [];
      for (const p of op.pathParams) {
        args.push(safeIdent(toCamel(p.name), TS_RESERVED));
      }
      if (op.hasBody) args.push("body");
      if (op.queryParams.length > 0) args.push("query");
      args.push("options");

      const pathExpr =
        op.pathParams.length === 0
          ? JSON.stringify(op.path)
          : "`" +
            op.path.replace(/\{([^}]+)\}/g, (_, name) => `\${encodeURIComponent(${safeIdent(toCamel(name), TS_RESERVED)})}`) +
            "`";

      const reqOpts = [];
      if (op.hasBody) reqOpts.push("body");
      if (op.queryParams.length > 0) reqOpts.push("query");
      reqOpts.push("...options");
      lines.push(`      ${mName}: (${args.join(", ")}) => client.request(${JSON.stringify(op.method)}, ${pathExpr}, { ${reqOpts.join(", ")} }),`);
    }
    lines.push("    },");
  }
  lines.push("  };");
  lines.push("}");
  lines.push("");

  return lines.join("\n");
}

// ---------------------------------------------------------------------------
// Go generator
// ---------------------------------------------------------------------------
function goType(s) {
  const t = schemaType(s);
  let base;
  switch (t.kind) {
    case "ref": base = toPascal(t.name); break;
    case "enum": base = "string"; break;
    case "string": base = "string"; break;
    case "integer": base = "int64"; break;
    case "number": base = "float64"; break;
    case "boolean": base = "bool"; break;
    case "array": base = `[]${goType(s.items)}`; break;
    case "object": base = "map[string]any"; break;
    default: base = "any"; break;
  }
  if (t.nullable && !base.startsWith("[]") && !base.startsWith("map[") && base !== "any") {
    return `*${base}`;
  }
  return base;
}

function generateGo(data) {
  const lines = [
    "// Code generated by sdk/scripts/generate.mjs from resources/openapi.json. DO NOT EDIT.",
    "",
    "package kasway",
    "",
    'import (',
    '\t"context"',
    '\t"net/url"',
    ')',
    "",
    "var _ = url.PathEscape",
    "",
  ];

  for (const [name, raw] of Object.entries(schemas)) {
    const tName = toPascal(name);
    const t = schemaType(raw);
    if (raw.description) {
      lines.push(`// ${tName}: ${sanitizeDoc(raw.description)}`);
    }
    if (t.kind === "enum") {
      lines.push(`type ${tName} string`);
      lines.push("");
      lines.push("const (");
      for (const v of t.values) {
        lines.push(`\t${tName}${toPascal(v)} ${tName} = ${JSON.stringify(v)}`);
      }
      lines.push(")");
      lines.push("");
    } else if (t.kind === "object" && Object.keys(t.properties).length > 0) {
      lines.push(`type ${tName} struct {`);
      for (const [prop, propSchema] of Object.entries(t.properties)) {
        const omit = t.required.has(prop) ? "" : ",omitempty";
        if (propSchema?.description) {
          lines.push(`\t// ${sanitizeDoc(propSchema.description)}`);
        }
        lines.push(`\t${toPascal(prop)} ${goType(propSchema)} \`json:"${prop}${omit}"\``);
      }
      lines.push("}");
      lines.push("");
    } else {
      lines.push(`type ${tName} ${goType(raw)}`);
      lines.push("");
    }
  }

  for (const tag of data.tags) {
    const svc = `${toPascal(tag)}Service`;
    const tagDesc = tagDescriptions.get(tag);
    lines.push(`// ${svc} exposes ${tag} endpoints${tagDesc ? `: ${sanitizeDoc(tagDesc)}.` : "."}`);
    lines.push(`type ${svc} struct{ client *Client }`);
    lines.push("");
    for (const op of data.byTag.get(tag)) {
      const mName = toPascal(op.stem);
      const args = ["ctx context.Context"];
      for (const p of op.pathParams) {
        args.push(`${safeIdent(toCamel(p.name), GO_RESERVED)} string`);
      }
      if (op.hasBody) args.push("body any");
      if (op.queryParams.length > 0) args.push("query map[string]string");

      let pathExpr;
      if (op.pathParams.length === 0) {
        pathExpr = JSON.stringify(op.path);
      } else {
        const parts = [];
        let last = 0;
        for (const m of op.path.matchAll(/\{([^}]+)\}/g)) {
          if (m.index > last) parts.push(JSON.stringify(op.path.slice(last, m.index)));
          parts.push(`url.PathEscape(${safeIdent(toCamel(m[1]), GO_RESERVED)})`);
          last = m.index + m[0].length;
        }
        if (last < op.path.length) parts.push(JSON.stringify(op.path.slice(last)));
        pathExpr = parts.join(" + ");
      }

      const bodyArg = op.hasBody ? "body" : "nil";
      const queryArg = op.queryParams.length > 0 ? "query" : "nil";
      const dl = docLines(op);
      lines.push(`// ${mName} — ${sanitizeDoc(dl[0])}`);
      for (const extra of dl.slice(1)) lines.push(extra === "" ? "//" : `// ${sanitizeDoc(extra)}`);
      lines.push(`func (s *${svc}) ${mName}(${args.join(", ")}) (any, error) {`);
      lines.push(`\tvar out any`);
      lines.push(`\terr := s.client.Do(ctx, ${JSON.stringify(op.method)}, ${pathExpr}, ${queryArg}, ${bodyArg}, &out)`);
      lines.push(`\treturn out, err`);
      lines.push("}");
      lines.push("");
    }
  }

  lines.push("func (c *Client) initServices() {");
  for (const tag of data.tags) {
    const field = toPascal(tag);
    lines.push(`\tc.${field} = &${field}Service{client: c}`);
  }
  lines.push("}");
  lines.push("");

  return lines.join("\n");
}

// ---------------------------------------------------------------------------
// Dart / Flutter generator
// ---------------------------------------------------------------------------
function dartType(s) {
  const t = schemaType(s);
  let base;
  switch (t.kind) {
    case "ref": base = toPascal(t.name); break;
    case "enum": base = "String"; break;
    case "string": base = "String"; break;
    case "integer": base = "int"; break;
    case "number": base = "double"; break;
    case "boolean": base = "bool"; break;
    case "array": base = `List<${dartType(s.items)}>`; break;
    case "object": base = "Map<String, dynamic>"; break;
    default: base = "dynamic"; break;
  }
  return t.nullable && base !== "dynamic" ? `${base}?` : base;
}

function generateDart(data) {
  const lines = [
    "// Code generated by sdk/scripts/generate.mjs from resources/openapi.json. DO NOT EDIT.",
    "",
    "import 'client.dart';",
    "",
  ];

  for (const [name, raw] of Object.entries(schemas)) {
    const tName = toPascal(name);
    const t = schemaType(raw);
    if (raw.description) {
      lines.push(`/// ${sanitizeDoc(raw.description)}`);
    }
    if (t.kind === "enum") {
      lines.push(`enum ${tName} {`);
      for (let i = 0; i < t.values.length; i++) {
        const v = t.values[i];
        const comma = i === t.values.length - 1 ? ";" : ",";
        lines.push(`  ${safeIdent(toCamel(v), DART_RESERVED)}(${JSON.stringify(v)})${comma}`);
      }
      lines.push("");
      lines.push(`  const ${tName}(this.value);`);
      lines.push("  final String value;");
      lines.push("}");
      lines.push("");
    } else if (t.kind === "object" && Object.keys(t.properties).length > 0) {
      lines.push(`class ${tName} {`);
      const fields = Object.entries(t.properties);
      lines.push(`  const ${tName}({`);
      for (const [prop] of fields) {
        const req = t.required.has(prop) ? "required " : "";
        lines.push(`    ${req}this.${safeIdent(toCamel(prop), DART_RESERVED)},`);
      }
      lines.push("  });");
      lines.push("");
      for (const [prop, propSchema] of fields) {
        const dt = dartType(propSchema);
        const nullMark = t.required.has(prop) || dt === "dynamic" || dt.endsWith("?") ? "" : "?";
        if (propSchema?.description) {
          lines.push(`  /// ${sanitizeDoc(propSchema.description)}`);
        }
        lines.push(`  final ${dt}${nullMark} ${safeIdent(toCamel(prop), DART_RESERVED)};`);
      }
      lines.push("");
      lines.push("  Map<String, dynamic> toJson() => {");
      for (const [prop] of fields) {
        const ident = safeIdent(toCamel(prop), DART_RESERVED);
        if (t.required.has(prop)) {
          lines.push(`        ${JSON.stringify(prop)}: ${ident},`);
        } else {
          lines.push(`        if (${ident} != null) ${JSON.stringify(prop)}: ${ident},`);
        }
      }
      lines.push("      };");
      lines.push("}");
      lines.push("");
    } else {
      lines.push(`typedef ${tName} = ${dartType(raw)};`);
      lines.push("");
    }
  }

  for (const tag of data.tags) {
    const cls = `${toPascal(tag)}Api`;
    const tagDesc = tagDescriptions.get(tag);
    if (tagDesc) lines.push(`/// ${sanitizeDoc(tagDesc)}.`);
    lines.push(`class ${cls} {`);
    lines.push(`  const ${cls}(this._client);`);
    lines.push("  final KaswayClient _client;");
    lines.push("");
    for (const op of data.byTag.get(tag)) {
      const mName = safeIdent(toCamel(op.stem), DART_RESERVED);
      const posArgs = op.pathParams.map((p) => `String ${safeIdent(toCamel(p.name), DART_RESERVED)}`);
      const namedArgs = [];
      if (op.hasBody) namedArgs.push("Object? body");
      if (op.queryParams.length > 0) namedArgs.push("Map<String, dynamic>? query");
      const allArgs = [...posArgs];
      if (namedArgs.length > 0) allArgs.push(`{${namedArgs.join(", ")}}`);

      const pathExpr =
        op.pathParams.length === 0
          ? `'${op.path}'`
          : "'" +
            op.path.replace(/\{([^}]+)\}/g, (_, name) => `\${Uri.encodeComponent(${safeIdent(toCamel(name), DART_RESERVED)})}`) +
            "'";

      const reqNamed = [];
      if (op.hasBody) reqNamed.push("body: body");
      if (op.queryParams.length > 0) reqNamed.push("query: query");
      for (const dl of docLines(op)) lines.push(dl === "" ? "  ///" : `  /// ${sanitizeDoc(dl)}`);
      lines.push(`  Future<dynamic> ${mName}(${allArgs.join(", ")}) =>`);
      lines.push(`      _client.request('${op.method}', ${pathExpr}${reqNamed.length ? ", " + reqNamed.join(", ") : ""});`);
      lines.push("");
    }
    lines.push("}");
    lines.push("");
  }

  return lines.join("\n");
}

// ---------------------------------------------------------------------------
// Rust generator
// ---------------------------------------------------------------------------
function rustType(s) {
  const t = schemaType(s);
  let base;
  switch (t.kind) {
    case "ref": base = toPascal(t.name); break;
    case "enum": base = "String"; break;
    case "string": base = "String"; break;
    case "integer": base = "i64"; break;
    case "number": base = "f64"; break;
    case "boolean": base = "bool"; break;
    case "array": base = `Vec<${rustType(s.items)}>`; break;
    case "object": base = "serde_json::Value"; break;
    default: base = "serde_json::Value"; break;
  }
  return t.nullable ? `Option<${base}>` : base;
}

function generateRust(data) {
  const lines = [
    "// Code generated by sdk/scripts/generate.mjs from resources/openapi.json. DO NOT EDIT.",
    "",
    "use serde::{Deserialize, Serialize};",
    "use serde_json::Value;",
    "",
    "use crate::client::{encode_path_segment, KaswayClient, KaswayError};",
    "",
  ];

  for (const [name, raw] of Object.entries(schemas)) {
    const tName = toPascal(name);
    const t = schemaType(raw);
    if (raw.description) {
      lines.push(`/// ${sanitizeDoc(raw.description)}`);
    }
    if (t.kind === "enum") {
      lines.push("#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]");
      lines.push(`pub enum ${tName} {`);
      for (let i = 0; i < t.values.length; i++) {
        const v = t.values[i];
        if (i === 0) lines.push("    #[default]");
        lines.push(`    #[serde(rename = ${JSON.stringify(v)})]`);
        lines.push(`    ${toPascal(v)},`);
      }
      lines.push("}");
      lines.push("");
    } else if (t.kind === "object" && Object.keys(t.properties).length > 0) {
      lines.push("#[derive(Debug, Clone, Default, Serialize, Deserialize)]");
      lines.push(`pub struct ${tName} {`);
      for (const [prop, propSchema] of Object.entries(t.properties)) {
        const rt = rustType(propSchema);
        const isOpt = !t.required.has(prop);
        const fieldType = isOpt && !rt.startsWith("Option<") ? `Option<${rt}>` : rt;
        const fieldName = rustIdent(prop);
        if (propSchema?.description) {
          lines.push(`    /// ${sanitizeDoc(propSchema.description)}`);
        }
        if (isOpt) lines.push('    #[serde(skip_serializing_if = "Option::is_none")]');
        lines.push(`    #[serde(rename = ${JSON.stringify(prop)})]`);
        lines.push(`    pub ${fieldName}: ${fieldType},`);
      }
      lines.push("}");
      lines.push("");
    } else {
      lines.push(`pub type ${tName} = ${rustType(raw)};`);
      lines.push("");
    }
  }

  lines.push("impl KaswayClient {");
  for (const tag of data.tags) {
    const fnName = rustIdent(tag);
    const structName = `${toPascal(tag)}Api`;
    const tagDesc = tagDescriptions.get(tag);
    if (tagDesc) lines.push(`    /// ${sanitizeDoc(tagDesc)}.`);
    lines.push(`    pub fn ${fnName}(&self) -> ${structName}<'_> {`);
    lines.push(`        ${structName} { client: self }`);
    lines.push("    }");
    lines.push("");
  }
  lines.push("}");
  lines.push("");

  for (const tag of data.tags) {
    const structName = `${toPascal(tag)}Api`;
    const tagDesc = tagDescriptions.get(tag);
    if (tagDesc) lines.push(`/// ${sanitizeDoc(tagDesc)}.`);
    lines.push(`pub struct ${structName}<'a> {`);
    lines.push("    client: &'a KaswayClient,");
    lines.push("}");
    lines.push("");
    lines.push(`impl<'a> ${structName}<'a> {`);
    for (const op of data.byTag.get(tag)) {
      const mName = rustIdent(op.stem);
      const args = ["&self"];
      for (const p of op.pathParams) {
        args.push(`${rustIdent(p.name)}: &str`);
      }
      if (op.hasBody) args.push("body: Option<&Value>");
      if (op.queryParams.length > 0) args.push("query: Option<&[(&str, &str)]>");

      let pathExpr;
      if (op.pathParams.length === 0) {
        pathExpr = JSON.stringify(op.path);
      } else {
        const fmt = op.path.replace(/\{([^}]+)\}/g, "{}");
        const fmtArgs = op.pathParams.map((p) => `encode_path_segment(${rustIdent(p.name)})`);
        pathExpr = `&format!(${JSON.stringify(fmt)}, ${fmtArgs.join(", ")})`;
      }

      const bodyArg = op.hasBody ? "body" : "None";
      const queryArg = op.queryParams.length > 0 ? "query" : "None";
      for (const dl of docLines(op)) lines.push(dl === "" ? "    ///" : `    /// ${sanitizeDoc(dl)}`);
      lines.push(`    pub async fn ${mName}(${args.join(", ")}) -> Result<Value, KaswayError> {`);
      lines.push(`        self.client.request(${JSON.stringify(op.method)}, ${pathExpr}, ${queryArg}, ${bodyArg}).await`);
      lines.push("    }");
      lines.push("");
    }
    lines.push("}");
    lines.push("");
  }

  return lines.join("\n");
}

const data = collectOperations();
writeFile("sdk/ts/src/generated.ts", generateTS(data));
writeFile("sdk/go/generated.go", generateGo(data));
writeFile("sdk/dart/lib/src/generated.dart", generateDart(data));
writeFile("sdk/rust/src/generated.rs", generateRust(data));

console.log(
  `Generated 4 SDKs: ${data.pathCount} paths, ${data.opCount} operations, ${data.schemaCount} schemas, ${data.tags.length} tags.`
);
