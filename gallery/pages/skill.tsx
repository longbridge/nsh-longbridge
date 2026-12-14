// The Agent skill page: what the library's skill gives a coding agent, a few
// things to ask for once it is in, the command that installs it (one per
// package manager), where its files land, what it covers, the MCP server
// (one setup per client, and its tools) and where to read more. Everything is
// the site's chrome; the tabs and the copy button are the library's.

import { Clipboard, openUrl, Scroll, signal, Text, View, type JSX } from "nsh";
import { Button, Tabs, TabsList, TabsTrigger } from "nsh-longbridge";
import { ArrowRight, ArrowUpRight } from "nsh-icon-lucide";
import { componentPages } from "../catalog";
import { navigate } from "../router";
import { Code } from "../ui/code";
import { Glyph } from "../ui/icons";
import { Page, Section } from "../ui/layout";
import { columnWidth, contentWidth, narrow } from "../ui/screen";
import { REPOSITORY, site } from "../ui/site";
import { cardStyle, focusRing, ink } from "../ui/site-ui";

const SKILL_SOURCE = `${REPOSITORY}/tree/main/skills/nsh-longbridge`;
const SKILLS_SITE = "https://skills.sh";

/** The install command for each package manager. */
const managers = [
  { id: "npx", command: "npx skills add longbridge/nsh-longbridge" },
  { id: "pnpm", command: "pnpm dlx skills add longbridge/nsh-longbridge" },
  { id: "bun", command: "bunx skills add longbridge/nsh-longbridge" },
];

/** The MCP server's command, for any client: no clone, Node 18 or later. */
const MCP_SERVER = "npx -y github:longbridge/nsh-longbridge";

/** How each client adds the MCP server. */
const clients = [
  { id: "Claude Code", text: `claude mcp add nsh-longbridge -- ${MCP_SERVER}`, prompt: true },
  { id: "Codex", text: `codex mcp add nsh-longbridge -- ${MCP_SERVER}`, prompt: true },
  {
    id: "JSON",
    text: `{
  "mcpServers": {
    "nsh-longbridge": {
      "command": "npx",
      "args": ["-y", "github:longbridge/nsh-longbridge"]
    }
  }
}`,
    prompt: false,
  },
];

/** The MCP server's tools, and what each does. */
const tools = [
  { name: "list_components, search_components", does: "Every component, or those for what the UI needs, with what to use instead." },
  { name: "get_component", does: "A component's reference: props, events, parts, examples; with full, its whole spec." },
  { name: "get_tokens, get_rules", does: "A component's tokens, a preset theme file or how theming works; the skill's rules." },
  { name: "check_usage", does: "Reads TSX, Rust or a theme file and reports every name the specs do not define, with the closest one they do." },
  { name: "add_to_project", does: "The edits that make an app depend on the library." },
  { name: "create_theme", does: "A theme file from a few tokens, checked against their names and kinds." },
];

/** Things to ask for, and the components the skill steers each to. */
const prompts = [
  { text: "Add a settings screen with a name field and a weekly digest switch.", uses: "Field, Input, Switch" },
  { text: "Build an invoices table I can sort and select from.", uses: "DataTable" },
  { text: "Ask before deleting a project, and offer Undo after archiving one.", uses: "AlertDialog, Toast" },
  { text: "Restyle the app with a larger radius and the green preset.", uses: "The theme file" },
];

/** What the skill covers, from its own sections. */
const covers: { title: string; body: () => JSX.Element }[] = [
  {
    title: "Sets the library up",
    body: () => (
      <>
        It recognizes an app that uses the library, in TSX, Rust or both, and adds it when you ask:{" "}
        <Mono>nsh add github:longbridge/nsh-longbridge</Mono>.
      </>
    ),
  },
  {
    title: "Makes it the app's ui layer",
    body: () => (
      <>
        A library component wherever one fits, instead of a new control written over <Mono>nsh/base</Mono>. The app's
        own <Mono>src/ui/</Mono> keeps its compositions and domain pieces.
      </>
    ),
  },
  {
    title: "Picks the right component",
    body: () => (
      <>
        Forms as Fields. Select, Combobox or RadioGroup for one value from a set. AlertDialog for a question, Dialog for
        a form, a toast with Undo for what can be undone. Table or DataTable by the rows.
      </>
    ),
  },
  {
    title: "Themes through tokens",
    body: () => (
      <>
        The app's theme file for the whole app, a ThemeScope for a region, <Mono>class</Mono> and <Mono>style</Mono>{" "}
        for one instance. No copied components, no raw colors.
      </>
    ),
  },
  {
    title: "Tests what it builds",
    body: () => (
      <>Every overlay and control a feature adds is pressed by its label in a test, then checked in light and dark.</>
    ),
  },
  {
    title: "Looks names up",
    body: () => (
      <>
        One reference per component, generated from the specs: usage, props, events, parts, examples. Agents look a
        name up there instead of guessing it.
      </>
    ),
  },
];

function Mono(props: { children: string }) {
  return (
    <Text class="font-mono" style={{ color: site().ink, fontSize: 12.5 }}>
      {props.children}
    </Text>
  );
}

/** Two columns where they fit, one on phones. */
const columns = (gap: number) => {
  const w = contentWidth();
  return columnWidth(w, w >= 600 ? 2 : 1, gap);
};

function Prompts() {
  const s = () => site();
  return (
    <View class="flex-row flex-wrap gap-4">
      {prompts.map((p) => (
        <View class="gap-3 px-5 py-4" style={{ ...cardStyle(), borderRadius: 14, width: columns(16) }}>
          <View class="flex-row gap-3">
            <Text class="font-mono" style={{ color: s().citrus, fontSize: 13, lineHeight: 23 }}>
              ›
            </Text>
            <Text class="flex-1" style={{ color: s().ink, fontSize: 15, lineHeight: 23, letterSpacing: -0.1 }}>
              {p.text}
            </Text>
          </View>
          <Text class="font-mono" style={{ color: s().faint, fontSize: 11.5, marginLeft: 20 }}>
            {p.uses}
          </Text>
        </View>
      ))}
    </View>
  );
}

const manager = signal("npx");
const copied = signal(false);
const command = () => managers.find((m) => m.id === manager())!.command;

async function copyCommand() {
  await Clipboard.writeText(command());
  copied.set(true);
  setTimeout(() => copied.set(false), 1600);
}

function Install() {
  const s = () => site();
  const size = () => (narrow() ? 12 : 13);
  return (
    <View class="gap-5">
      <View class="overflow-hidden" style={cardStyle()}>
        <View class="h-[49px] flex-row items-center justify-between gap-3 pl-3 pr-2" style={{ borderBottomWidth: 1, borderColor: s().line }}>
          <Tabs value={manager()} onChange={(e) => manager.set(e.value)}>
            <TabsList size="xs" accessibilityLabel="Package manager">
              {managers.map((m) => (
                <TabsTrigger value={m.id}>
                  <Text>{m.id}</Text>
                </TabsTrigger>
              ))}
            </TabsList>
          </Tabs>
          <Button size="xs" variant="outline" icon={copied() ? "check" : "copy"} accessibilityLabel="Copy the command" onPress={copyCommand}>
            <Text>{copied() ? "Copied" : "Copy"}</Text>
          </Button>
        </View>
        {/* Sideways on a phone, where the longest command is wider than the card. */}
        <Scroll horizontal style={{ backgroundColor: s().code.bg }} contentClass={`flex-row items-center gap-3 py-4 ${narrow() ? "px-4" : "px-5"}`}>
          <Text class="font-mono" style={{ color: s().citrus, fontSize: size(), lineHeight: 21 }}>
            $
          </Text>
          {/* `Code` reads its text once: one per manager, the chosen one shown. */}
          {managers.map((m) => (
            <If when={manager() === m.id}>
              <Code text={m.command} size={size()} numbers={false} />
            </If>
          ))}
        </Scroll>
      </View>
      <View class="gap-2">
        <Text style={{ color: s().muted, fontSize: 14.5, lineHeight: 23 }}>
          Add <Mono>-g</Mono> to install it for every project on your machine instead of this one.
        </Text>
        <Text style={{ color: s().muted, fontSize: 14.5, lineHeight: 23 }}>
          Skills are folders of instructions that coding agents load when a task needs them.{" "}
          <Text
            class={`rounded-sm ${focusRing}`}
            style={{ color: s().citrus, fontWeight: "550", cursor: "pointer" }}
            hoverStyle={{ textDecorationLine: "underline" }}
            role="link"
            onPress={() => openUrl(SKILLS_SITE)}
          >
            More on skills.sh
          </Text>
        </Text>
      </View>
    </View>
  );
}

const client = signal("Claude Code");
const mcpCopied = signal(false);
const setup = () => clients.find((c) => c.id === client())!;

async function copySetup() {
  await Clipboard.writeText(setup().text);
  mcpCopied.set(true);
  setTimeout(() => mcpCopied.set(false), 1600);
}

function Mcp() {
  const s = () => site();
  const size = () => (narrow() ? 12 : 13);
  return (
    <View class="gap-5">
      <View class="overflow-hidden" style={cardStyle()}>
        <View class="h-[49px] flex-row items-center justify-between gap-3 pl-3 pr-2" style={{ borderBottomWidth: 1, borderColor: s().line }}>
          <Tabs value={client()} onChange={(e) => client.set(e.value)}>
            <TabsList size="xs" accessibilityLabel="Client">
              {clients.map((c) => (
                <TabsTrigger value={c.id}>
                  <Text>{c.id}</Text>
                </TabsTrigger>
              ))}
            </TabsList>
          </Tabs>
          <Button size="xs" variant="outline" icon={mcpCopied() ? "check" : "copy"} accessibilityLabel="Copy the setup" onPress={copySetup}>
            <Text>{mcpCopied() ? "Copied" : "Copy"}</Text>
          </Button>
        </View>
        <Scroll horizontal style={{ backgroundColor: s().code.bg }} contentClass={`flex-row items-start gap-3 py-4 ${narrow() ? "px-4" : "px-5"}`}>
          <If when={setup().prompt}>
            <Text class="font-mono" style={{ color: s().citrus, fontSize: size(), lineHeight: 21 }}>
              $
            </Text>
          </If>
          {/* `Code` reads its text once: one per client, the chosen one shown. */}
          {clients.map((c) => (
            <If when={client() === c.id}>
              <Code text={c.text} size={size()} numbers={false} />
            </If>
          ))}
        </Scroll>
      </View>
      <Text style={{ color: s().muted, fontSize: 14.5, lineHeight: 23 }}>
        The JSON goes in the app's <Mono>.mcp.json</Mono> (Cursor: <Mono>.cursor/mcp.json</Mono>). Node 18 or later;
        nothing to clone. Add <Mono>#&lt;commit&gt;</Mono> after the repository to serve the docs of the commit the app
        uses.
      </Text>
      <View class="gap-3">
        {tools.map((tool) => (
          <View class="gap-1">
            <Mono>{tool.name}</Mono>
            <Text style={{ color: s().muted, fontSize: 14.5, lineHeight: 23 }}>{tool.does}</Text>
          </View>
        ))}
      </View>
    </View>
  );
}

/** One place the skill lands: its path and what it is. */
function Path(props: { path: string; children?: JSX.Element }) {
  return (
    <View class="gap-1">
      <Text class="font-mono" style={{ color: site().ink, fontSize: 13, lineHeight: 20 }}>
        {props.path}
      </Text>
      <Text style={{ color: site().muted, fontSize: 13.5, lineHeight: 21 }}>{props.children}</Text>
    </View>
  );
}

function Where() {
  const s = () => site();
  const side = () => contentWidth() >= 600;
  const Row = (props: { label: string; command: string; last?: boolean; children?: JSX.Element }) => (
    <View
      class={side() ? "flex-row gap-6 px-5 py-5" : "gap-4 px-5 py-5"}
      style={{ borderBottomWidth: props.last ? 0 : 1, borderColor: s().line }}
    >
      <View class="gap-1" style={side() ? { width: 168 } : undefined}>
        <Text style={{ color: s().ink, fontSize: 14, fontWeight: "600" }}>{props.label}</Text>
        <Text class="font-mono" style={{ color: s().faint, fontSize: 11.5 }}>
          {props.command}
        </Text>
      </View>
      <View class="flex-1 min-w-0 gap-4">{props.children}</View>
    </View>
  );
  return (
    <View class="gap-5">
      <View class="overflow-hidden" style={cardStyle()}>
        <Row label="This project" command="skills add">
          <Path path=".agents/skills/nsh-longbridge/">
            SKILL.md and its references/. Agents that read .agents/skills (Codex, Cursor and others) use it there.
          </Path>
          <Path path=".claude/skills/nsh-longbridge">A link to it, for Claude Code.</Path>
          <Path path="skills-lock.json">
            The version installed. Commit it, and <Mono>npx skills install</Mono> restores the skill.
          </Path>
        </Row>
        <Row label="Every project" command="skills add -g" last>
          <Path path="~/.agents/skills/nsh-longbridge/">SKILL.md and its references/.</Path>
          <Path path="~/.claude/skills/nsh-longbridge">A link to it, for Claude Code.</Path>
        </Row>
      </View>
      <Text style={{ color: s().muted, fontSize: 14.5, lineHeight: 23 }}>
        <Mono>npx skills update</Mono> brings it up to date with the library.
      </Text>
    </View>
  );
}

function Covers() {
  const s = () => site();
  return (
    <View class="flex-row flex-wrap" style={{ columnGap: 32, rowGap: 28 }}>
      {covers.map((c) => (
        <View class="gap-1.5" style={{ width: columns(32) }}>
          <View class="flex-row items-center gap-2">
            <View style={{ width: 6, height: 6, borderRadius: 3, backgroundColor: s().citrusFill }} />
            <Text style={{ color: s().ink, fontSize: 15, fontWeight: "600", letterSpacing: -0.2 }}>{c.title}</Text>
          </View>
          <Text style={{ color: s().muted, fontSize: 14, lineHeight: 22, marginLeft: 14 }}>{c.body()}</Text>
        </View>
      ))}
    </View>
  );
}

/** A way on: a card with a name, a line and an arrow (up and out when it leaves the site). */
function Link(props: { title: string; line: string; external?: boolean; onPress: () => void }) {
  const s = () => site();
  return (
    <View
      class={`gap-1 ${focusRing}`}
      style={{ width: columns(16), paddingHorizontal: 16, paddingVertical: 14, borderRadius: 12, borderWidth: 1, borderColor: s().border, cursor: "pointer" }}
      hoverStyle={{ backgroundColor: s().hover }}
      role="link"
      accessibilityLabel={props.title}
      onPress={props.onPress}
    >
      <View class="flex-row items-center gap-1.5">
        <Text style={{ color: s().ink, fontSize: 14.5, fontWeight: "550", letterSpacing: -0.1 }}>{props.title}</Text>
        <Glyph icon={props.external ? ArrowUpRight : ArrowRight} size={14} class={ink(s().muted)} />
      </View>
      <Text style={{ color: s().muted, fontSize: 13, lineHeight: 19 }}>{props.line}</Text>
    </View>
  );
}

export function SkillPage() {
  return (
    <Page
      eyebrow="Overview"
      title="Agent skill"
      description="Coding agents building an NSH app with this library get its skill, which works alongside NSH's own skill: which component to use, how to compose, theme and test them."
    >
      <Section title="What to ask for" description="Once the skill is in, describe the screen you want. The agent picks the components, puts them together and tests them.">
        <Prompts />
      </Section>
      <Section title="Install" description="Run it in your app's folder.">
        <Install />
      </Section>
      <Section title="Where it goes" description="The skill is a folder of Markdown: SKILL.md, and a reference per component.">
        <Where />
      </Section>
      <Section title="What it covers" description="What the skill tells an agent, in short.">
        <Covers />
      </Section>
      <Section title="MCP server" description="For agents that take tools: the same references on demand, and a check of the code against the specs.">
        <Mcp />
      </Section>
      <Section title="Learn more">
        <View class="flex-row flex-wrap gap-4">
          <Link title="The skill on GitHub" line="SKILL.md and its references, as installed." external onPress={() => openUrl(SKILL_SOURCE)} />
          <Link title="Components" line="Every component, with its variants, states and tokens." onPress={() => navigate(componentPages[0].id)} />
          <Link title="Theme studio" line="Make the theme file your agent's app will read." onPress={() => navigate("customize")} />
          <Link title="skills.sh" line="Skills for coding agents, and the skills command." external onPress={() => openUrl(SKILLS_SITE)} />
        </View>
      </Section>
    </Page>
  );
}
