// The ContextMenu page: a file list whose rows answer the secondary button
// (a held finger on a touch screen), an area with checkbox and radio items,
// sizes, and a disabled one.

import { keymap, signal, Text, View } from "nsh";
import {
  Badge,
  ContextMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuSubTrigger,
  type Size,
} from "nsh-longbridge";
import { Demo, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sizes: Size[] = ["xs", "sm", "md", "lg"];

const files = [
  { name: "Q3 roadmap.pdf", note: "2.4 MB · Edited 2 hours ago" },
  { name: "Brand guidelines.fig", note: "18 MB · Edited yesterday" },
  { name: "Customer interviews.docx", note: "640 KB · Edited last week" },
];
const folders = ["Design", "Planning", "Archive"];

export function ContextMenuPage() {
  const last = signal("");
  return (
    <Page
      eyebrow="Components"
      title="Context Menu"
      description="The actions of a row, a file or an area, where the pointer is: the secondary button opens it with a pointer, a held finger on a touch screen, where it is a sheet at the bottom of a phone. Its items are the Dropdown Menu's."
    >
      <Demo
        hero
        class="items-stretch"
        label={last() === "" ? "Right-click a file, or hold a finger on it." : `Chose: ${last()}`}
      >
        <View class="w-full max-w-[560px] self-center">
          {files.map((f, i) => (
            <FileRow name={f.name} note={f.note} last={i === files.length - 1} onSelect={last.set} />
          ))}
        </View>
      </Demo>

      <Section
        title="An area"
        description="The trigger is any element. Checkbox and radio items keep the menu open while the app sets their values."
      >
        <CanvasDemo />
      </Section>

      <Section
        title="Sizes"
        description="The size is set on the menu: its rows' height and text. Touch screens get 44 point rows whatever it is."
      >
        <Demo row>
          {sizes.map((size) => (
            <ContextMenu
              size={size}
              trigger={
                <View class="h-16 w-28 items-center justify-center rounded-md border border-dashed border-border">
                  <Text class="text-sm text-muted-foreground">{size}</Text>
                </View>
              }
            >
              <DropdownMenuItem icon="copy">
                <Text>Copy</Text>
              </DropdownMenuItem>
              <DropdownMenuItem icon="download">
                <Text>Download</Text>
              </DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem variant="destructive" icon="trash-2">
                <Text>Delete</Text>
              </DropdownMenuItem>
            </ContextMenu>
          ))}
        </Demo>
      </Section>

      <Section title="Disabled" description="A disabled menu does not open: the secondary button and a held finger do nothing there.">
        <Demo>
          <ContextMenu
            disabled
            trigger={
              <View class="h-16 w-56 items-center justify-center rounded-md border border-dashed border-border">
                <Text class="text-sm text-muted-foreground">No menu here</Text>
              </View>
            }
          >
            <DropdownMenuItem>
              <Text>Copy</Text>
            </DropdownMenuItem>
          </ContextMenu>
        </Demo>
      </Section>

      <TokensSection
        prefix="menu"
        component="ContextMenu"
        note="A context menu has no tokens of its own: these are the menu's, shared with Dropdown Menu and Select's list. The popup's fill, edge, corners and shadow are the popover tokens."
      />
    </Page>
  );
}

/** A file in a list: its actions on the secondary button. */
function FileRow(props: { name: string; note: string; last: boolean; onSelect: (what: string) => void }) {
  const moved = signal<string | null>(null);
  const chose = (what: string) => props.onSelect(`${what} · ${props.name}`);
  return (
    <ContextMenu
      contentClass="w-52"
      trigger={
        <View class={`flex-row items-center gap-3 px-2 py-3 ${props.last ? "" : "border-b border-border"}`}>
          <View class="flex-1 gap-0.5">
            <Text class="truncate text-sm font-medium text-foreground">{props.name}</Text>
            <Text class="text-xs text-muted-foreground">{props.note}</Text>
          </View>
          <If when={moved()}>
            <Badge variant="secondary">
              <Text>{moved()!}</Text>
            </Badge>
          </If>
        </View>
      }
    >
      <DropdownMenuItem icon="tag" onSelect={() => chose("Rename")}>
        <Text>Rename</Text>
      </DropdownMenuItem>
      <DropdownMenuItem icon="copy" onSelect={() => chose("Duplicate")}>
        <Text>Duplicate</Text>
        <DropdownMenuShortcut>
          <Text>{keymap.label("mod+d")}</Text>
        </DropdownMenuShortcut>
      </DropdownMenuItem>
      <DropdownMenuSub
        trigger={
          <DropdownMenuSubTrigger icon="arrow-right">
            <Text>Move to</Text>
          </DropdownMenuSubTrigger>
        }
      >
        {folders.map((folder) => (
          <DropdownMenuItem
            onSelect={() => {
              moved.set(folder);
              chose(`Move to ${folder}`);
            }}
          >
            <Text>{folder}</Text>
          </DropdownMenuItem>
        ))}
      </DropdownMenuSub>
      <DropdownMenuItem icon="download" onSelect={() => chose("Download")}>
        <Text>Download</Text>
      </DropdownMenuItem>
      <DropdownMenuSeparator />
      <DropdownMenuItem variant="destructive" icon="trash-2" onSelect={() => chose("Delete")}>
        <Text>Delete</Text>
        <DropdownMenuShortcut>
          <Text>{keymap.label("mod+backspace")}</Text>
        </DropdownMenuShortcut>
      </DropdownMenuItem>
    </ContextMenu>
  );
}

/** A canvas: what it shows (checkbox items) and its zoom (radio items). */
function CanvasDemo() {
  const grid = signal(true);
  const rulers = signal(false);
  const zoom = signal("100");
  return (
    <Demo label={`Grid ${grid() ? "on" : "off"} · rulers ${rulers() ? "on" : "off"} · zoom ${zoom()}%`}>
      <ContextMenu
        contentClass="w-52"
        trigger={
          <View class="h-40 w-full max-w-[480px] items-center justify-center rounded-md border border-dashed border-border">
            <Text class="text-sm text-muted-foreground">Right-click, or hold a finger, anywhere here</Text>
          </View>
        }
      >
        <DropdownMenuLabel>
          <Text>Show</Text>
        </DropdownMenuLabel>
        <DropdownMenuCheckboxItem closeOnSelect={false} checked={grid()} onChange={(e) => grid.set(e.checked)}>
          <Text>Grid</Text>
        </DropdownMenuCheckboxItem>
        <DropdownMenuCheckboxItem closeOnSelect={false} checked={rulers()} onChange={(e) => rulers.set(e.checked)}>
          <Text>Rulers</Text>
        </DropdownMenuCheckboxItem>
        <DropdownMenuSeparator />
        <DropdownMenuLabel>
          <Text>Zoom</Text>
        </DropdownMenuLabel>
        <DropdownMenuRadioGroup value={zoom()} onChange={(e) => zoom.set(e.value)}>
          <DropdownMenuRadioItem closeOnSelect={false} value="50">
            <Text>50%</Text>
          </DropdownMenuRadioItem>
          <DropdownMenuRadioItem closeOnSelect={false} value="100">
            <Text>100%</Text>
          </DropdownMenuRadioItem>
          <DropdownMenuRadioItem closeOnSelect={false} value="200">
            <Text>200%</Text>
          </DropdownMenuRadioItem>
        </DropdownMenuRadioGroup>
      </ContextMenu>
    </Demo>
  );
}
