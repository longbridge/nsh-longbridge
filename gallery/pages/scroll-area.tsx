// The Scroll Area page: a list of tags, a row that scrolls sideways, a grid
// that scrolls both ways, when the bars show, and a look of the app's own.

import { Text, View } from "nsh";
import { ScrollArea, Separator } from "nsh-longbridge";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const tags = Array.from({ length: 50 }, (_, i) => `v1.2.0-beta.${50 - i}`);

const works = [
  { title: "Ornella Binni", place: "Lake Como", tint: "bg-chart-1" },
  { title: "Tom Byrom", place: "Snowdonia", tint: "bg-chart-2" },
  { title: "Vladimir Malyav", place: "Lofoten", tint: "bg-chart-3" },
  { title: "Ana Pérez", place: "Atacama", tint: "bg-chart-4" },
  { title: "Kenji Mori", place: "Hokkaido", tint: "bg-chart-5" },
  { title: "Lea Novak", place: "Dolomites", tint: "bg-chart-1" },
];

const columns = ["Symbol", "Name", "Sector", "Region", "Currency", "Exchange", "Lot", "Listed"];
const rows = Array.from({ length: 30 }, (_, i) => [
  `SYM${String(i + 1).padStart(2, "0")}`,
  `Company ${i + 1}`,
  ["Energy", "Health", "Software", "Retail", "Banking"][i % 5],
  ["Europe", "Americas", "Asia"][i % 3],
  ["EUR", "USD", "JPY"][i % 3],
  ["XAMS", "XNYS", "XTKS"][i % 3],
  String((i % 4 + 1) * 100),
  `20${10 + (i % 15)}`,
]);

const notes = Array.from(
  { length: 12 },
  (_, i) => `Release ${12 - i}: faster start, smaller downloads, and fixes for scrolling inside dialogs.`,
);

export function ScrollAreaPage() {
  return (
    <Page
      eyebrow="Components"
      title="Scroll Area"
      description="A region that scrolls its content, up and down, sideways or both. On the desktops its bars are thin and round in the theme's colors, shown while it scrolls; touch screens keep the system's own."
    >
      <Demo hero>
        <ScrollArea class="h-72 w-48 rounded-md border border-border">
          <View class="p-4">
            <Text class="mb-4 text-sm font-medium leading-none text-foreground">Tags</Text>
            {tags.map((tag, i) => (
              <View>
                <If when={i > 0}>
                  <Separator class="my-2" />
                </If>
                <Text class="text-sm text-foreground">{tag}</Text>
              </View>
            ))}
          </View>
        </ScrollArea>
      </Demo>

      <Section
        title="Orientation"
        description="Sideways for a row wider than its place, both ways for a grid; with both, each bar stops before the corner."
      >
        <Demos>
          <Demo label='orientation="horizontal"'>
            <ScrollArea orientation="horizontal" class="w-full max-w-[384px] rounded-md border border-border">
              <View class="flex-row gap-4 p-4">
                {works.map((w) => (
                  <View class="w-[150px] gap-2">
                    <View class={`h-[200px] rounded-md ${w.tint}`} />
                    <Text class="text-xs text-muted-foreground">
                      <Text class="font-semibold text-foreground">{w.title}</Text>
                      {` · ${w.place}`}
                    </Text>
                  </View>
                ))}
              </View>
            </ScrollArea>
          </Demo>
          <Demo label='orientation="both" mode="always"'>
            <ScrollArea orientation="both" mode="always" class="h-64 w-full max-w-[384px] rounded-md border border-border">
              <View class="w-[800px]">
                <View class="flex-row border-b border-border bg-muted/50">
                  {columns.map((c) => (
                    <Text class="w-[100px] px-3 py-2 text-xs font-medium text-muted-foreground">{c}</Text>
                  ))}
                </View>
                {rows.map((r) => (
                  <View class="flex-row border-b border-border">
                    {r.map((cell) => (
                      <Text class="w-[100px] px-3 py-2 text-sm text-foreground">{cell}</Text>
                    ))}
                  </View>
                ))}
              </View>
            </ScrollArea>
          </Demo>
        </Demos>
      </Section>

      <Section
        title="When the bars show"
        description="scrolling (the default) shows a bar while the content scrolls; hover also when the pointer reaches its edge, where the bar then takes the pointer; always whenever the content overflows."
      >
        <Demos>
          <Demo label='mode="scrolling"'>
            <Notes mode="scrolling" />
          </Demo>
          <Demo label='mode="hover"'>
            <Notes mode="hover" />
          </Demo>
          <Demo label='mode="always"'>
            <Notes mode="always" />
          </Demo>
        </Demos>
      </Section>

      <Section
        title="A look of your own"
        description="The bars' and thumbs' classes come after the library's look: a wider bar with a track, a thumb in the primary color. The bars sit over the content, so content under a filled track keeps room for it."
      >
        <Demo>
          <ScrollArea
            mode="always"
            scrollbarClass="w-3 bg-muted"
            thumbClass="bg-primary/50 hover:bg-primary/70 active:bg-primary"
            class="h-48 w-full max-w-[320px] rounded-md border border-border"
          >
            {/* Room at the end for the filled bar (w-3) and more: a line can be drawn a little wider than it was measured. */}
            <View class="gap-3 p-4 pe-10">
              {notes.map((n) => (
                <Text class="text-sm text-foreground">{n}</Text>
              ))}
            </View>
          </ScrollArea>
        </Demo>
      </Section>

      <TokensSection prefix="scrollbar" component="Scroll Area" note="Its bars read the scroll bar tokens, which the library's other scroll bars will share." />
    </Page>
  );
}

function Notes(props: { mode: "hover" | "scrolling" | "always" }) {
  return (
    <ScrollArea mode={props.mode} class="h-40 w-full max-w-[220px] rounded-md border border-border">
      <View class="gap-3 p-4">
        {notes.map((n) => (
          <Text class="text-sm text-foreground">{n}</Text>
        ))}
      </View>
    </ScrollArea>
  );
}
