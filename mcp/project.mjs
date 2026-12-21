// The app the server runs for: which revision of the library it pins, and
// the edits that make it depend on the library (`add_to_project`), as
// README's "Install" says: `nsh.json` `"dependencies"` for a TSX app, the
// crate in `Cargo.toml` for a Rust one. At a release (the served commit is a
// tag `v<version>`, as `npx -y github:longbridge/nsh-longbridge#v0.1.0`
// installs it) the dependency takes that release from crates.io, as
// `nsh add nsh-longbridge` writes it (`"^0.1.0"`); at any other commit, that
// commit from GitHub. A dependency that already follows the library's
// releases (crates.io, or a GitHub tag) never becomes a commit.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { REPOSITORY, ROOT, ToolError, isObject } from "./data.mjs";

const PACKAGE = "nsh-longbridge";
const GITHUB = "longbridge/nsh-longbridge";
const SHA = /^[0-9a-f]{7,40}$/;

let served;
/** The commit of the docs this server serves: `NSH_LONGBRIDGE_REV`; the
 * commit npm installed (`npx -y github:…#<rev>` records it in the
 * `.package-lock.json` beside the package); or the checkout's `HEAD`.
 * `null` when none says. */
export function servedRevision() {
  if (served !== undefined) return served;
  served = null;
  const env = process.env.NSH_LONGBRIDGE_REV;
  if (env && SHA.test(env)) return (served = env);
  try {
    const lock = JSON.parse(readFileSync(join(ROOT, "..", ".package-lock.json"), "utf8"));
    for (const [path, entry] of Object.entries(lock.packages ?? {})) {
      const rev = String(entry.resolved ?? "").match(/nsh-longbridge(?:\.git)?#([0-9a-f]{40})$/)?.[1];
      if (rev && resolve(ROOT, "..", "..", path) === ROOT) return (served = rev);
    }
  } catch {
    // Not installed by npm.
  }
  try {
    const rev = execFileSync("git", ["rev-parse", "HEAD"], { cwd: ROOT, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
    if (SHA.test(rev)) served = rev;
  } catch {
    // Not a checkout, or no git.
  }
  return served;
}

const readText = (path) => (existsSync(path) ? readFileSync(path, "utf8") : null);

const RELEASE_TAG = /^v?(\d+\.\d+\.\d+)$/;

let release;
/** The release the served commit is, `{ tag, version }`, or `null`: a tag
 * that names the package's own version (`v0.1.0` for 0.1.0, as `nsh add`
 * requires of a version tag), given by `NSH_LONGBRIDGE_TAG`; the tag npm
 * installed from (`npx -y github:…#v0.1.0` keeps it in the installing
 * `package.json`); or a tag at the checkout's commit. Only for a known
 * served commit. */
export function servedRelease() {
  if (release !== undefined) return release;
  release = null;
  if (!servedRevision()) return release;
  let version;
  try {
    version = JSON.parse(readFileSync(join(ROOT, "package.json"), "utf8")).version;
  } catch {
    return release;
  }
  const take = (tag) => {
    const m = String(tag ?? "").trim().match(RELEASE_TAG);
    if (m && m[1] === version) release = { tag: String(tag).trim(), version };
    return release;
  };
  const env = process.env.NSH_LONGBRIDGE_TAG;
  if (env !== undefined) return take(env);
  // Installed by npm: the spec it was installed by, `…#<tag>`.
  if (existsSync(join(ROOT, "..", ".package-lock.json"))) {
    try {
      const { name } = JSON.parse(readFileSync(join(ROOT, "package.json"), "utf8"));
      const spec = JSON.parse(readFileSync(join(ROOT, "..", "..", "package.json"), "utf8")).dependencies?.[name];
      return take(String(spec ?? "").split("#")[1]);
    } catch {
      return release;
    }
  }
  try {
    const tags = execFileSync("git", ["tag", "--points-at", servedRevision()], { cwd: ROOT, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
    for (const tag of tags.split("\n")) if (take(tag)) break;
  } catch {
    // Not a checkout, or no git.
  }
  return release;
}

/** The library's revision `dir`'s lock files pin: `Cargo.lock` (a Rust
 * app's Git dependency) or `nsh.lock` (a TSX app's), looked for in `dir`
 * and the directories above it. */
export function pinnedRevision(dir) {
  for (let d = resolve(dir); ; d = dirname(d)) {
    const cargo = readText(join(d, "Cargo.lock"));
    if (cargo) {
      for (const block of cargo.split(/\n(?=\[\[package\]\])/)) {
        if (!new RegExp(`^name = "${PACKAGE}"$`, "m").test(block)) continue;
        const rev = block.match(/^source = "git\+[^"#]*#([0-9a-f]{40})"$/m)?.[1];
        if (rev) return { rev, file: join(d, "Cargo.lock") };
      }
    }
    const nsh = readText(join(d, "nsh.lock"));
    if (nsh) {
      try {
        const entry = JSON.parse(nsh).packages?.find((p) => p?.name === PACKAGE && typeof p.commit === "string" && SHA.test(p.commit));
        if (entry) return { rev: entry.commit, file: join(d, "nsh.lock") };
      } catch {
        // Not a lock this tool reads.
      }
    }
    if (dirname(d) === d) return null;
  }
}

const sameRev = (a, b) => a.startsWith(b) || b.startsWith(a);

/** A note for a tool's result when the app pins another revision of the
 * library than the docs served, or `null`. */
export function versionNote(dir) {
  const pinned = pinnedRevision(dir);
  const rev = servedRevision();
  if (!pinned || !rev || sameRev(pinned.rev, rev)) return null;
  return [
    `Note: this app pins nsh-longbridge at ${pinned.rev.slice(0, 12)} (${pinned.file}), but these docs are of ${rev.slice(0, 12)}.`,
    `Serve the matching docs: \`npx -y github:${GITHUB}#${pinned.rev}\` in the app's .mcp.json.`,
  ].join("\n");
}

// ---- Edits ----

/** Whether the crates.io requirement `req` (a caret requirement, or a bare
 * version, which Cargo and nsh read as one: `0.1`, `^0.1.0`) takes
 * `version`. Any other requirement takes nothing here, and is replaced. */
export function accepts(req, version) {
  const r = String(req).trim().match(/^\^?(\d+)(?:\.(\d+))?(?:\.(\d+))?$/);
  const v = String(version).match(/^(\d+)\.(\d+)\.(\d+)$/);
  if (!r || !v) return false;
  const [a, b, c] = r.slice(1).map((n) => (n === undefined ? undefined : Number(n)));
  const [x, y, z] = v.slice(1).map(Number);
  const atLeast = x > a || (x === a && (y > (b ?? 0) || (y === (b ?? 0) && z >= (c ?? 0))));
  if (!atLeast) return false;
  // The leftmost nonzero part stays.
  if (a > 0 || b === undefined) return x === a;
  if (b > 0 || c === undefined) return x === a && y === b;
  return x === a && y === b && z === c;
}

/** The crates.io requirement a `Cargo.toml` entry's value states (`"0.1"`,
 * `{ version = "0.1" }`), or `null`: a Git or path dependency, or a table
 * this tool does not read. */
function cargoRequirement(value) {
  const plain = value.match(/^"([^"]*)"\s*(#.*)?$/);
  if (plain) return plain[1];
  if (!/^\{.*\}\s*(#.*)?$/.test(value) || /\b(git|path)\s*=/.test(value)) return null;
  return value.match(/\bversion\s*=\s*"([^"]*)"/)?.[1] ?? null;
}

/** `Cargo.toml` with the library in `[dependencies]` at `pin`: a release
 * from crates.io (`{ version }`, as `"^x.y.z"`) or a commit from GitHub
 * (`{ rev }`). At a release, a requirement that takes it stays; at a
 * commit, an entry that follows releases (crates.io, or a Git `tag`). */
function cargoEdit(text, pin) {
  const line = pin.version
    ? `${PACKAGE} = "^${pin.version}"`
    : `${PACKAGE} = { git = "${REPOSITORY}", rev = "${pin.rev}" }`;
  const lines = text.split("\n");
  const header = (l) => /^\s*\[/.test(l);
  const start = lines.findIndex((l) => /^\s*\[dependencies\]\s*(#.*)?$/.test(l));
  if (lines.some((l) => new RegExp(`^\\s*\\[dependencies\\.${PACKAGE}\\]`).test(l))) {
    return { error: `[dependencies.${PACKAGE}] is a table of its own: write \`${line}\` in its place by hand` };
  }
  if (start < 0) {
    const body = text.endsWith("\n") || !text ? text : `${text}\n`;
    return { text: `${body}\n[dependencies]\n${line}\n`, before: null, line };
  }
  let end = lines.length;
  for (let i = start + 1; i < lines.length; i++) {
    if (header(lines[i])) {
      end = i;
      break;
    }
  }
  for (let i = start + 1; i < end; i++) {
    const entry = lines[i].match(new RegExp(`^\\s*${PACKAGE}\\s*=\\s*(.*)$`));
    if (!entry) continue;
    if (lines[i].trim() === line) return { text, before: lines[i], line };
    const req = cargoRequirement(entry[1]);
    if (pin.version && req !== null && accepts(req, pin.version)) return { text, before: lines[i], line: lines[i].trim(), takes: true };
    if (!pin.version && (req !== null || /\btag\s*=/.test(entry[1]))) return { text, before: lines[i], line: lines[i].trim(), kept: true };
    if (!lines[i].includes("}") && lines[i].includes("{")) {
      return { error: `${PACKAGE}'s entry spans several lines: write \`${line}\` in its place by hand` };
    }
    const before = lines[i];
    lines[i] = line;
    return { text: lines.join("\n"), before, line };
  }
  // After the section's last entry.
  let at = end;
  while (at > start + 1 && !lines[at - 1].trim()) at--;
  lines.splice(at, 0, line);
  return { text: lines.join("\n"), before: null, line };
}

/** `nsh.json` with the library in `"dependencies"` at `pin`, keeping its
 * indentation: a release as `nsh add nsh-longbridge` lists it, from
 * crates.io (`"^x.y.z"`), or a commit as `nsh add --rev` does (`{ github,
 * rev }`). At a release, a crates.io requirement that takes it stays; at a
 * commit, an entry that follows releases (a crates.io requirement, a
 * GitHub `tag`, or a GitHub `version` alone). */
function nshJsonEdit(text, pin) {
  let config;
  try {
    config = JSON.parse(text);
  } catch {
    return { error: "nsh.json is not valid JSON." };
  }
  if (config.dependencies !== undefined && !isObject(config.dependencies)) {
    return { error: "nsh.json requires an object for dependencies." };
  }
  const entry = pin.version ? `^${pin.version}` : { github: GITHUB, rev: pin.rev };
  const before = config.dependencies?.[PACKAGE];
  if (JSON.stringify(before) === JSON.stringify(entry)) return { text, before, line: entry };
  if (pin.version && typeof before === "string" && accepts(before, pin.version)) return { text, before, line: before, takes: true };
  const followsReleases =
    typeof before === "string" ||
    (isObject(before) && before.rev === undefined && before.path === undefined && (before.tag !== undefined || before.version !== undefined));
  if (!pin.version && followsReleases) return { text, before, line: before, kept: true };
  config.dependencies = { ...(config.dependencies ?? {}), [PACKAGE]: entry };
  const indent = text.match(/^[ \t]+(?=")/m)?.[0] ?? "  ";
  return { text: `${JSON.stringify(config, null, indent)}${text.endsWith("\n") ? "\n" : ""}`, before: before ?? null, line: entry };
}

/** The app's shape, read from its files: TSX (`nsh.json` without
 * `"rust"`), Rust (`nsh.json` with `"rust"` crates, or a `Cargo.toml`
 * alone). */
function shape(dir) {
  const nshJson = readText(join(dir, "nsh.json"));
  const files = [];
  if (nshJson !== null) {
    let config = {};
    try {
      config = JSON.parse(nshJson);
    } catch {
      // Reported by the edit.
    }
    if (!isObject(config)) throw new ToolError("nsh.json must contain an object.");
    const crates = typeof config.rust === "string" ? [config.rust] : config.rust ?? [];
    if (!Array.isArray(crates) || crates.some((c) => typeof c !== "string" || !c.trim())) {
      throw new ToolError("nsh.json must name one or more crate directories in rust.");
    }
    if (crates.length) {
      for (const c of crates) files.push({ kind: "cargo", path: join(dir, c, "Cargo.toml") });
      return { mode: "rust", files };
    }
    return { mode: "tsx", files: [{ kind: "nsh", path: join(dir, "nsh.json") }] };
  }
  if (existsSync(join(dir, "Cargo.toml"))) return { mode: "rust", files: [{ kind: "cargo", path: join(dir, "Cargo.toml") }] };
  return { mode: null, files: [] };
}

/** The edits that make the app in `dir` depend on the library at `rev`
 * (the served revision by default), written when `apply`. */
export function addToProject({ dir, rev, apply }) {
  const app = resolve(dir);
  if (!existsSync(app)) throw new ToolError(`No directory ${app}`);
  const target = rev ?? servedRevision();
  if (!target) {
    throw new ToolError("The revision of these docs is not known (not installed from GitHub by npm, nor a checkout): pass rev, a commit of longbridge/nsh-longbridge");
  }
  if (!SHA.test(target)) throw new ToolError(`rev is a commit (hex): ${target}`);
  // The served release, unless another commit was asked for.
  const tagged = rev === undefined || rev === servedRevision() ? servedRelease() : null;
  const pin = tagged ? { version: tagged.version } : { rev: target };
  const { mode, files } = shape(app);
  if (!mode) {
    throw new ToolError(`${app} has no nsh.json or Cargo.toml: create the app first (\`nsh new\`), then add the library`);
  }
  const out = [
    `App: ${app} (${mode === "tsx" ? "TSX" : "Rust"}). nsh-longbridge ${tagged ? `${tagged.version} from crates.io (tag ${tagged.tag}, ${target})` : `at ${target}`}.`,
    "",
  ];
  if (existsSync(join(app, "package.json"))) {
    out.push("package.json: left as it is (nsh resolves the library from nsh.json or Cargo.toml, not npm).", "");
  }
  const edits = [];
  let failed = 0;
  for (const f of files) {
    const shown = relative(app, f.path) || f.path;
    const text = readText(f.path);
    if (text === null) {
      out.push(`${shown}: missing (nsh.json "rust" names it)`);
      failed++;
      continue;
    }
    const edit = f.kind === "cargo" ? cargoEdit(text, pin) : nshJsonEdit(text, pin);
    if (edit.error) {
      out.push(`${shown}: ${edit.error}`);
      failed++;
      continue;
    }
    const wanted = f.kind === "cargo" ? edit.line : `"${PACKAGE}": ${JSON.stringify(edit.line)}`;
    if (edit.takes) {
      out.push(`${shown}: already depends on nsh-longbridge at a requirement that takes this release (${wanted})`);
      continue;
    }
    if (edit.kept) {
      out.push(`${shown}: left as it is: it follows the library's releases (${wanted}), not a commit`);
      continue;
    }
    if (edit.text === text) {
      out.push(`${shown}: already depends on nsh-longbridge ${tagged ? "at this release" : "at this commit"} (${wanted})`);
      continue;
    }
    edits.push({ path: f.path, text: edit.text });
    const before = edit.before ? ` (was ${typeof edit.before === "string" ? edit.before.trim() : JSON.stringify(edit.before)})` : "";
    out.push(`${shown}: ${f.kind === "cargo" ? "[dependencies]" : '"dependencies"'} gets ${wanted}${before}`);
  }
  // A missing or unsupported crate in a multi-crate app should not
  // leave the other manifests pinned to a different revision.
  if (failed) return { text: ["No files written.", ...out].join("\n"), failed };
  if (apply) for (const edit of edits) writeFileSync(edit.path, edit.text);
  const changed = edits.length;
  out.push("");
  if (mode === "tsx") {
    out.push(
      `Then: nsh.lock pins what nsh resolves; \`${tagged ? `nsh add ${PACKAGE}@^${tagged.version}` : `nsh add github:${GITHUB} --rev ${target}`}\` makes the same edit and writes the lock. Import components from "nsh-longbridge": import { Button } from "nsh-longbridge";`,
    );
  } else {
    out.push(
      `Then: \`use nsh_longbridge::*;\` in the Rust code (Cargo.lock pins the ${tagged ? "release" : "commit"} on the next build); TSX in the app imports from "nsh-longbridge" as well.${tagged ? ` In an app with nsh.json, \`nsh add ${PACKAGE}@^${tagged.version}\` also lists it in nsh.json "dependencies" and nsh.lock.` : ""}`,
    );
  }
  out.push(
    tagged
      ? `The MCP server at the same release: { "command": "npx", "args": ["-y", "github:${GITHUB}#${tagged.tag}"] }`
      : `The MCP server at the same commit: { "command": "npx", "args": ["-y", "github:${GITHUB}#${target}"] }`,
  );
  if (!apply && changed) out.unshift("Dry run: nothing written; apply: true writes these edits.", "");
  if (apply && changed) out.unshift(`Written: ${changed} file${changed === 1 ? "" : "s"}.`, "");
  return { text: out.join("\n"), failed };
}
