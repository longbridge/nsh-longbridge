// The Tree page: a file explorer, sizes, a settings sidebar without guides,
// disabled items and a disabled tree, thousands of items.

import { signal, Text, View } from "nsh";
import { Icon, type Size, Tree, type TreeEntry, type TreeItem } from "nsh-longbridge";
import { Demo, Demos, Page, Row, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sizes: Size[] = ["xs", "sm", "md", "lg"];

const files: TreeItem[] = [
  {
    id: "src",
    label: "src",
    children: [
      {
        id: "src/components",
        label: "components",
        children: [
          { id: "src/components/button.rs", label: "button.rs" },
          { id: "src/components/tree.rs", label: "tree.rs" },
          { id: "src/components/tabs.rs", label: "tabs.rs" },
        ],
      },
      {
        id: "src/theme",
        label: "theme",
        children: [
          { id: "src/theme/tokens.rs", label: "tokens.rs" },
          { id: "src/theme/scope.rs", label: "scope.rs" },
        ],
      },
      { id: "src/lib.rs", label: "lib.rs" },
    ],
  },
  {
    id: "docs",
    label: "docs",
    children: [
      { id: "docs/conventions.md", label: "conventions.md" },
      { id: "docs/tokens.md", label: "tokens.md" },
    ],
  },
  { id: "assets", label: "assets", expandable: true },
  { id: "Cargo.toml", label: "Cargo.toml" },
  { id: "README.md", label: "README.md" },
];

// A file explorer's row: a folder or a file icon, then the name.
const fileRow = (entry: TreeEntry) => (
  <View class="min-w-0 flex-1 flex-row items-center gap-2">
    <Icon name={entry.folder ? "folder" : "file"} />
    <Text class="min-w-0 flex-1 truncate">{entry.label}</Text>
  </View>
);

const settings: TreeItem[] = [
  {
    id: "account",
    label: "Account",
    children: [
      { id: "profile", label: "Profile" },
      { id: "security", label: "Security" },
      { id: "sessions", label: "Sessions" },
    ],
  },
  {
    id: "workspace",
    label: "Workspace",
    children: [
      { id: "members", label: "Members" },
      { id: "billing", label: "Billing" },
      { id: "integrations", label: "Integrations" },
    ],
  },
  { id: "notifications", label: "Notifications" },
  { id: "appearance", label: "Appearance" },
];

const withDisabled: TreeItem[] = [
  {
    id: "drafts",
    label: "Drafts",
    children: [
      { id: "drafts/q3", label: "Q3 review" },
      { id: "drafts/locked", label: "Locked draft", disabled: true },
      { id: "drafts/plan", label: "Plan" },
    ],
  },
  { id: "archive", label: "Archive", disabled: true, children: [{ id: "archive/2025", label: "2025" }] },
  { id: "shared", label: "Shared" },
];

// 50 folders of 100 files: only the rows in view are made.
const many: TreeItem[] = Array.from({ length: 50 }, (_, f) => ({
  id: `f${f}`,
  label: `Folder ${f + 1}`,
  children: Array.from({ length: 100 }, (_, i) => ({ id: `f${f}/${i}`, label: `File ${f + 1}.${i + 1}` })),
}));

export function TreePage() {
  return (
    <Page
      eyebrow="Components"
      title="Tree"
      description="Items that hold items: files and folders, a settings sidebar, an outline. Folders expand and collapse with a chevron, one item is selected, guides show the levels, and the keys move through it."
    >
      <Demo hero>
        <ExplorerDemo />
      </Demo>

      <Section
        title="Sizes"
        description="A row is as tall as a control of its size, so a tree lines up with the buttons and fields beside it. A level is the chevron's width and the gap: a child's chevron sits under its parent's label."
      >
        <Demo class="items-stretch">
          {sizes.map((size) => (
            <Row label={size}>
              <Tree
                class="h-[160px] w-[240px]"
                size={size}
                items={files}
                defaultExpanded={["src", "src/theme"]}
                defaultSelected="src/theme/tokens.rs"
                renderItem={fileRow}
                accessibilityLabel={`Files, ${size}`}
              />
            </Row>
          ))}
        </Demo>
      </Section>

      <Section
        title="Without guides"
        description="guides={false} for a shallow tree: a settings sidebar of sections and pages, its labels alone."
      >
        <SettingsDemo />
      </Section>

      <Section
        title="Disabled"
        description="A disabled item is dimmed, the keys pass over it and presses do nothing; a disabled tree takes no focus, presses or keys."
      >
        <Demos>
          <Demo label="Disabled items">
            <Tree
              class="h-[180px] w-[220px]"
              items={withDisabled}
              defaultExpanded={["drafts"]}
              defaultSelected="drafts/plan"
              accessibilityLabel="Documents"
            />
          </Demo>
          <Demo label="A disabled tree">
            <Tree
              class="h-[180px] w-[220px]"
              items={withDisabled}
              defaultExpanded={["drafts"]}
              defaultSelected="drafts/plan"
              disabled
              accessibilityLabel="Documents, disabled"
            />
          </Demo>
        </Demos>
      </Section>

      <Section
        title="Thousands of items"
        description="5,050 items in 50 folders: the rows are virtualized, so only those in view are made and the children of a collapsed folder never are. Type a folder's number to jump to it."
      >
        <Demo>
          <Tree
            class="h-[280px] w-[260px]"
            size="sm"
            items={many}
            defaultExpanded={["f0", "f1"]}
            renderItem={fileRow}
            accessibilityLabel="Many files"
          />
        </Demo>
      </Section>

      <TokensSection prefix="tree" component="Tree" />
    </Page>
  );
}

function ExplorerDemo() {
  const expanded = signal<string[]>(["src", "src/components"]);
  const selected = signal<string | null>("src/components/tree.rs");
  const opened = signal("tree.rs");
  return (
    <View class="w-full max-w-[560px] flex-row rounded-xl border border-border bg-card">
      <View class="w-[240px] border-r border-border p-1.5">
        <Tree
          class="h-[300px]"
          size="sm"
          items={files}
          expanded={expanded()}
          onExpandedChange={(e) => expanded.set(e.expanded)}
          selected={selected()}
          onSelectedChange={(e) => selected.set(e.selected)}
          onAction={(e) => opened.set(e.id.split("/").pop() ?? e.id)}
          renderItem={fileRow}
          accessibilityLabel="Files"
        />
      </View>
      <View class="flex-1 gap-2 p-5">
        <Text class="text-sm font-medium text-foreground">{opened()}</Text>
        <Text class="text-xs text-muted-foreground">{`Selected: ${selected() ?? "nothing"}`}</Text>
        <Text class="text-xs text-muted-foreground">
          A double press or Return opens a file. The arrows move the selection, Right and Left expand and collapse.
        </Text>
      </View>
    </View>
  );
}

function SettingsDemo() {
  const page = signal<string | null>("security");
  return (
    <Demo>
      <View class="w-full max-w-[520px] flex-row gap-6">
        <Tree
          class="h-[260px] w-[200px]"
          items={settings}
          defaultExpanded={["account", "workspace"]}
          selected={page()}
          onSelectedChange={(e) => page.set(e.selected)}
          guides={false}
          accessibilityLabel="Settings"
        />
        <View class="flex-1 gap-1">
          <Text class="text-base font-semibold text-foreground">
            {settings.flatMap((s) => [s, ...(s.children ?? [])]).find((s) => s.id === page())?.label ?? ""}
          </Text>
          <Text class="text-sm text-muted-foreground">The page the sidebar selected.</Text>
        </View>
      </View>
    </Demo>
  );
}
