#!/usr/bin/env node
// An MCP server (stdio) for coding agents building apps with nsh-longbridge:
// the components to choose from, each one's reference and full spec, the
// tokens, the themes and the skill's rules, looked up on demand.
//
//   npx -y github:longbridge/nsh-longbridge          (an app's .mcp.json)
//   node mcp/server.mjs                              (in this repository)
//
// It serves the files this repository already generates and checks
// (`cargo test --test skill`, `--test tokens`): the skill's references, the
// component specs, `docs/tokens.md` and `themes/*.json`; it keeps no copy of
// its own. No dependencies: Node 18 or later.
//
// Protocol: MCP over stdio, JSON-RPC 2.0, one message per line (stdin in,
// stdout out, logs on stderr). Tools only: `initialize`, `tools/list`,
// `tools/call`, `ping`.

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const SKILL = join(ROOT, "skills/nsh-longbridge");
const REFERENCES = join(SKILL, "references");
const SPECS = join(ROOT, "docs/components");
const THEMES = join(ROOT, "themes");
const PROTOCOLS = ["2025-06-18", "2025-03-26", "2024-11-05"];

const read = (path) => readFileSync(path, "utf8");
const version = JSON.parse(read(join(ROOT, "package.json"))).version;

// ---- Data ----

/** Each row of the component index: its key (file name), its names, what
 * it is for and what it is not for. */
function loadComponents() {
  const rows = [];
  for (const line of read(join(REFERENCES, "components.md")).split("\n")) {
    const link = line.match(/^\| \[`(\w+)`\]\(([\w-]+)\.md\)(.*?) \| (.*) \| (.*) \|$/);
    if (!link) continue;
    const [, name, key, rest, forText, notFor] = link;
    const parts = [...rest.matchAll(/`(\w+)`/g)].map((m) => m[1]);
    rows.push({ key, name, parts, for: forText, notFor });
  }
  return rows;
}

const components = loadComponents();

const lower = (s) => String(s).toLowerCase();
const kebab = (s) => String(s).replace(/([a-z0-9])([A-Z])/g, "$1-$2").toLowerCase();

/** The component a name, a part's name or a file key names. */
function findComponent(name) {
  const n = lower(name).replace(/\s+/g, "");
  return (
    components.find((c) => c.key === n || lower(c.name) === n || c.key === kebab(name)) ??
    components.find((c) => c.parts.some((p) => lower(p) === n)) ??
    // A part the index does not list (`SelectItem`, `TabsTrigger`): the
    // component whose name starts it, the longest (`ToggleGroupItem` is
    // `ToggleGroup`'s, not `Toggle`'s).
    components
      .filter((c) => n.startsWith(lower(c.name)))
      .sort((a, b) => b.name.length - a.name.length)[0]
  );
}

/** A Markdown file without its generated-file comment. */
const markdown = (path) => read(path).replace(/^<!--[^\n]*-->\n+/, "");

/** The section of `text` under `## heading`, up to the next `## `. */
function section(text, heading) {
  const start = text.indexOf(`\n## ${heading}\n`);
  if (start < 0) return null;
  const end = text.indexOf("\n## ", start + 4);
  return text.slice(start + 1, end < 0 ? undefined : end).trim();
}

/** A component's tokens: the generated table in its spec. */
function tokenTable(key) {
  const spec = join(SPECS, `${key}.md`);
  if (!existsSync(spec)) return null;
  const m = read(spec).match(/<!-- tokens:[\w-]+ -->\n([\s\S]*?)<!-- \/tokens -->/);
  return m ? m[1].trim() : null;
}

const presets = () =>
  readdirSync(THEMES)
    .filter((f) => f.endsWith(".json"))
    .map((f) => f.slice(0, -5));

const componentList = () =>
  components
    .map((c) => `- ${c.name}${c.parts.length ? ` (${c.parts.join(", ")})` : ""}: ${c.for}`)
    .join("\n");

// ---- Tools ----

const TOOLS = [
  {
    name: "list_components",
    description:
      "Every nsh-longbridge component with its parts and what it is for. Start here before building UI: use a library component wherever one fits.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
    run: () => `${components.length} components. get_component gives one's props, events, parts and examples.\n\n${componentList()}`,
  },
  {
    name: "search_components",
    description:
      "Find components by what they are for (\"date range\", \"status pill\", \"confirm delete\"): matches names, uses and the references' text, best first, with what to use instead.",
    inputSchema: {
      type: "object",
      properties: { query: { type: "string", description: "Words describing the UI needed" } },
      required: ["query"],
      additionalProperties: false,
    },
    run: ({ query }) => {
      const words = lower(query).split(/[^a-z0-9]+/).filter((w) => w.length > 1);
      if (!words.length) throw new Error("query has no words");
      const scored = components
        .map((c) => {
          const head = lower(`${c.name} ${c.parts.join(" ")}`);
          const uses = lower(c.for);
          const body = lower(read(join(REFERENCES, `${c.key}.md`)));
          let score = 0;
          for (const w of words) {
            if (head.includes(w)) score += 10;
            if (uses.includes(w)) score += 5;
            if (body.includes(w)) score += 1;
          }
          return { c, score };
        })
        .filter((s) => s.score > 0)
        .sort((a, b) => b.score - a.score)
        .slice(0, 8);
      if (!scored.length) return `No component matches "${query}". list_components lists them all.`;
      return scored
        .map(({ c }) => `## ${c.name}\nFor: ${c.for}\nNot for: ${c.notFor}`)
        .join("\n\n");
    },
  },
  {
    name: "get_component",
    description:
      "One component's reference: usage, when not to use it, its props, events, parts and examples in TSX and Rust. full: true gives its whole spec instead (look, states, tokens, decisions).",
    inputSchema: {
      type: "object",
      properties: {
        name: { type: "string", description: "A component or part name (Select, SelectItem), case-insensitive" },
        full: { type: "boolean", description: "The whole spec rather than the reference" },
      },
      required: ["name"],
      additionalProperties: false,
    },
    run: ({ name, full }) => {
      const c = findComponent(name);
      if (!c) throw new Error(`No component "${name}". list_components lists them all.`);
      return full ? read(join(SPECS, `${c.key}.md`)) : markdown(join(REFERENCES, `${c.key}.md`));
    },
  },
  {
    name: "get_tokens",
    description:
      "Theme tokens. With component: its tokens, their derived defaults and values. With preset: that theme file (a cssVars object an app's nsh.json \"theme\" can start from). With neither: how theming works (tiers, scopes, theme files) and the presets.",
    inputSchema: {
      type: "object",
      properties: {
        component: { type: "string", description: "A component name" },
        preset: { type: "string", description: "A theme preset: default, compact, a color preset" },
      },
      additionalProperties: false,
    },
    run: ({ component, preset }) => {
      if (preset) {
        const p = lower(preset);
        if (!presets().includes(p)) throw new Error(`No preset "${preset}": ${presets().join(", ")}`);
        return read(join(THEMES, `${p}.json`));
      }
      if (component) {
        const c = findComponent(component);
        if (!c) throw new Error(`No component "${component}". list_components lists them all.`);
        const table = tokenTable(c.key);
        if (!table) return `${c.name} declares no tokens of its own.`;
        return `# ${c.name} tokens\n\nSet them in the app's theme file, or for one region in a ThemeScope.\n\n${table}`;
      }
      return `${markdown(join(REFERENCES, "theming.md"))}\n\n## Presets\n\n${presets().join(", ")}: get_tokens with preset gives one.`;
    },
  },
  {
    name: "get_rules",
    description:
      "The rules for building with nsh-longbridge: the library is the app's ui layer, forms are Fields, looks change through tokens, composition, testing. Read once before writing screens.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
    run: () =>
      read(join(SKILL, "SKILL.md"))
        .replace(/^---[\s\S]*?---\n+/, "")
        .replace(/\]\(references\/([\w-]+)\.md\)/g, "] (get_component $1)"),
  },
];

// ---- Protocol ----

const send = (message) => process.stdout.write(`${JSON.stringify(message)}\n`);
const reply = (id, result) => send({ jsonrpc: "2.0", id, result });
const fail = (id, code, message) => send({ jsonrpc: "2.0", id, error: { code, message } });

function handle(message) {
  const { id, method, params } = message;
  const request = id !== undefined && id !== null;
  switch (method) {
    case "initialize": {
      const asked = params?.protocolVersion;
      return reply(id, {
        protocolVersion: PROTOCOLS.includes(asked) ? asked : PROTOCOLS[0],
        capabilities: { tools: {} },
        serverInfo: { name: "nsh-longbridge", version },
        instructions:
          "nsh-longbridge is an NSH component library for TSX and Rust apps. Before building UI, call get_rules once, then list_components or search_components; never invent an API: look it up with get_component.",
      });
    }
    case "ping":
      return request && reply(id, {});
    case "tools/list":
      return reply(id, {
        tools: TOOLS.map(({ name, description, inputSchema }) => ({ name, description, inputSchema })),
      });
    case "tools/call": {
      const tool = TOOLS.find((t) => t.name === params?.name);
      if (!tool) return fail(id, -32602, `No tool ${String(params?.name)}`);
      try {
        return reply(id, { content: [{ type: "text", text: tool.run(params?.arguments ?? {}) }] });
      } catch (e) {
        return reply(id, { content: [{ type: "text", text: e.message }], isError: true });
      }
    }
    default:
      // Notifications (`notifications/initialized`, ...) get no answer.
      if (request) fail(id, -32601, `No method ${method}`);
  }
}

createInterface({ input: process.stdin }).on("line", (line) => {
  if (!line.trim()) return;
  let message;
  try {
    message = JSON.parse(line);
  } catch {
    return fail(null, -32700, "Parse error");
  }
  try {
    handle(message);
  } catch (e) {
    process.stderr.write(`nsh-longbridge mcp: ${e.stack ?? e}\n`);
    if (message.id !== undefined) fail(message.id, -32603, String(e.message ?? e));
  }
});
