// The Resizable page: a sidebar beside an editor over its output (nested
// groups, the indicator on their lines), side by side and stacked, the
// sizes a drag reports (with grips), a thicker line from the app's class,
// and a locked layout.

import { signal, Text, View } from "nsh";
import { ResizablePanel, ResizablePanelGroup } from "nsh-longbridge";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

/** A panel's content: its name in the middle. */
function Pane(props: { label: string; class?: string }) {
  return (
    <View class={`flex-1 items-center justify-center p-6 ${props.class ?? ""}`}>
      <Text class="text-sm font-semibold text-foreground">{props.label}</Text>
    </View>
  );
}

/** The frame a group fills: its edge and corners, clipping the panels. */
const frame = "w-full overflow-hidden rounded-lg border border-border";

export function ResizablePage() {
  const sizes = signal("Drag a handle");
  return (
    <Page
      eyebrow="Components"
      title="Resizable"
      description="Panels side by side or stacked that the user resizes by dragging the line between them. Groups nest; a pill on the line answers the pointer, and a grip can show where to drag."
    >
      <Demo hero class="items-stretch">
        <View class={`${frame} h-[320px] max-w-[560px] self-center`}>
          <ResizablePanelGroup handleAccessibilityLabel="Sidebar width">
            <ResizablePanel preferredSize={180} minSize={120} maxSize={280}>
              <Pane label="Sidebar" />
            </ResizablePanel>
            <ResizablePanel>
              <ResizablePanelGroup axis="vertical" handleAccessibilityLabel="Output height">
                <ResizablePanel>
                  <Pane label="Editor" />
                </ResizablePanel>
                <ResizablePanel preferredSize={110} minSize={60}>
                  <Pane label="Output" />
                </ResizablePanel>
              </ResizablePanelGroup>
            </ResizablePanel>
          </ResizablePanelGroup>
        </View>
      </Demo>

      <Section
        title="Side by side and stacked"
        description="The line is the handle: over it, the resize cursor and a short pill; held, the pill grows and solidifies. A panel stays within its minimum and maximum."
      >
        <Demos>
          <Demo label="Horizontal" class="items-stretch">
            <View class={`${frame} h-[200px]`}>
              <ResizablePanelGroup handleAccessibilityLabel="Width">
                <ResizablePanel>
                  <Pane label="One" />
                </ResizablePanel>
                <ResizablePanel>
                  <Pane label="Two" />
                </ResizablePanel>
              </ResizablePanelGroup>
            </View>
          </Demo>
          <Demo label="Vertical" class="items-stretch">
            <View class={`${frame} h-[200px]`}>
              <ResizablePanelGroup axis="vertical" handleAccessibilityLabel="Height">
                <ResizablePanel preferredSize={60} minSize={40}>
                  <Pane label="Header" />
                </ResizablePanel>
                <ResizablePanel minSize={60}>
                  <Pane label="Content" />
                </ResizablePanel>
              </ResizablePanelGroup>
            </View>
          </Demo>
        </Demos>
      </Section>

      <Section
        title="Keeping the sizes"
        description="When a drag ends, the group reports every panel's size, and each panel its own: pass them back as preferredSize to keep the layout. handleThumb puts a grip on each line, in place of the pill."
      >
        <Demo class="items-stretch">
          <View class="w-full gap-3">
            <View class={`${frame} h-[160px]`}>
              <ResizablePanelGroup
                handleThumb
                handleAccessibilityLabel="Column width"
                onResize={({ sizes: s }) => sizes.set(s.map((n) => Math.round(n)).join(" · "))}
              >
                <ResizablePanel minSize={80}>
                  <Pane label="A" />
                </ResizablePanel>
                <ResizablePanel minSize={80}>
                  <Pane label="B" />
                </ResizablePanel>
                <ResizablePanel minSize={80}>
                  <Pane label="C" />
                </ResizablePanel>
              </ResizablePanelGroup>
            </View>
            <Text class="text-sm tabular-nums text-muted-foreground">{sizes()}</Text>
          </View>
        </Demo>
      </Section>

      <Section
        title="Looks and a locked layout"
        description="The line's and the grip's classes go over their look. A disabled group keeps its sizes: no drags, no pill, the grip dimmed."
      >
        <Demos>
          <Demo label={'handleClass="w-[3px] bg-muted"'} class="items-stretch">
            <View class={`${frame} h-[160px]`}>
              <ResizablePanelGroup handleClass="w-[3px] bg-muted" handleAccessibilityLabel="Width">
                <ResizablePanel>
                  <Pane label="One" />
                </ResizablePanel>
                <ResizablePanel>
                  <Pane label="Two" class="bg-muted/40" />
                </ResizablePanel>
              </ResizablePanelGroup>
            </View>
          </Demo>
          <Demo label="disabled" class="items-stretch">
            <View class={`${frame} h-[160px]`}>
              <ResizablePanelGroup disabled handleThumb handleAccessibilityLabel="Width">
                <ResizablePanel preferredSize={120}>
                  <Pane label="Fixed" />
                </ResizablePanel>
                <ResizablePanel>
                  <Pane label="Rest" />
                </ResizablePanel>
              </ResizablePanelGroup>
            </View>
          </Demo>
        </Demos>
      </Section>

      <TokensSection prefix="resizable" component="Resizable" />
    </Page>
  );
}
