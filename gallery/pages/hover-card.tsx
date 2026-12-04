// The HoverCard page: a profile held open, mentions and a link, the four
// sides, delays, controlled.

import { signal, Text, View } from "nsh";
import { Avatar, Badge, Button, HoverCard, Switch } from "nsh-longbridge";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sides = ["top", "right", "bottom", "left"] as const;
const title = (s: string) => s[0].toUpperCase() + s.slice(1);

const people = {
  ada: { name: "Ada Lovelace", handle: "@ada", about: "Writes the notes nobody else reads twice. Maps, engines and long footnotes.", joined: "Joined December 2021" },
  grace: { name: "Grace Hopper", handle: "@grace", about: "Compilers, nanoseconds and plain words for machines.", joined: "Joined March 2022" },
};

export function HoverCardPage() {
  const heroShown = signal(true);
  const sidesShown = signal(false);
  return (
    <Page
      eyebrow="Components"
      title="Hover Card"
      description="A preview of what a mention or a link points at, next to it while the pointer rests on it. The keyboard focus opens nothing; on touch screens a press opens it."
    >
      <Demo hero class="pb-48 justify-start pt-16" inView={heroShown.set}>
        <HoverCard
          open={heroShown()}
          trigger={
            <Button variant="link">
              <Text>@ada</Text>
            </Button>
          }
        >
          <Profile person={people.ada} />
        </HoverCard>
      </Demo>

      <Section title="Mentions and links" description="Rest the pointer on a mention or on the link: the card opens after openDelay (600) and stays while the pointer moves onto it, closing closeDelay (300) after it left both.">
        <Demo class="items-stretch">
          {/* Gaps, not spaces, part the labels from the triggers: separate texts in a row trim their spaces. */}
          <View class="w-full max-w-[560px] gap-3 rounded-lg border border-border p-4">
            <View class="flex-row flex-wrap items-center gap-x-3 gap-y-1">
              <Text class="text-sm text-muted-foreground">Reviewed by</Text>
              <Mention person={people.ada} />
              <Mention person={people.grace} />
            </View>
            <View class="flex-row flex-wrap items-center gap-x-3 gap-y-1">
              <Text class="text-sm text-muted-foreground">Notes</Text>
              <HoverCard
                placement="top"
                align="start"
                class="w-80"
                trigger={<Text class="text-sm font-medium text-primary underline">Search, rebuilt: the design</Text>}
              >
                <LinkPreview />
              </HoverCard>
            </View>
          </View>
        </Demo>
      </Section>

      <Section title="Sides and alignment" description="Shown here held open. On the trigger's side, flipped to the other when only that one has room.">
        <Demo row class="gap-x-48 gap-y-32 py-32 px-40" inView={sidesShown.set}>
          {sides.map((p) => (
            <HoverCard
              placement={p}
              open={sidesShown()}
              class="w-44 p-3"
              trigger={
                <Button variant="outline">
                  <Text>{title(p)}</Text>
                </Button>
              }
            >
              <Text class="text-sm">{`Placed ${p}.`}</Text>
            </HoverCard>
          ))}
        </Demo>
      </Section>

      <Section title="Delays" description="openDelay and closeDelay, in milliseconds. Infinity: only Escape, a press outside or the app close it.">
        <Demos>
          {[
            { label: "At once", open: 0, close: 300 },
            { label: "Default", open: 600, close: 300 },
            { label: "Slow, stays", open: 1000, close: Infinity },
          ].map((d) => (
            <Demo label={`openDelay ${d.open} · closeDelay ${d.close}`}>
              <HoverCard openDelay={d.open} closeDelay={d.close} trigger={<Badge variant="secondary"><Text>{d.label}</Text></Badge>}>
                <Profile person={people.grace} />
              </HoverCard>
            </Demo>
          ))}
        </Demos>
      </Section>

      <Section title="Controlled" description="The app owns open: a switch elsewhere opens it too, and onOpenChange says why it asked.">
        <ControlledDemo />
      </Section>

      <TokensSection
        prefix="hover-card"
        component="HoverCard"
        note="Its fill, edge, corners, shadow and motion are the popup surface's popover-* tokens, on the Popover page."
      />
    </Page>
  );
}

type Person = (typeof people)["ada"];

/** A person's card: their picture, name, handle, a line about them, when they joined. */
function Profile(props: { person: Person }) {
  return (
    <View class="flex-row gap-4">
      <Avatar name={props.person.name} />
      <View class="flex-1 gap-1">
        <Text class="text-sm font-semibold">{props.person.name}</Text>
        <Text class="text-xs text-muted-foreground">{props.person.handle}</Text>
        <Text class="text-sm">{props.person.about}</Text>
        <Text class="pt-1 text-xs text-muted-foreground">{props.person.joined}</Text>
      </View>
    </View>
  );
}

/** A mention in running text, with its person's card. */
function Mention(props: { person: Person }) {
  return (
    <HoverCard trigger={<Text class="text-sm font-medium text-foreground underline">{props.person.handle}</Text>}>
      <Profile person={props.person} />
    </HoverCard>
  );
}

/** A link's preview: its title, a summary, the site. */
function LinkPreview() {
  return (
    <View class="gap-2">
      <View class="h-24 rounded-md bg-muted" />
      <Text class="text-sm font-semibold">Search, rebuilt: the design</Text>
      <Text class="text-sm text-muted-foreground">Why results come back in pages, how ranking is tuned, and what we left for later.</Text>
      <Text class="text-xs text-muted-foreground">docs.example.com</Text>
    </View>
  );
}

function ControlledDemo() {
  const open = signal(false);
  const reason = signal("—");
  return (
    <Demo row class="gap-6 pb-48 pt-12" label={`open: ${open()} · last change: ${reason()}`}>
      <HoverCard
        open={open()}
        onOpenChange={(e) => {
          open.set(e.open);
          reason.set(e.reason);
        }}
        trigger={
          <Button variant="link">
            <Text>@grace</Text>
          </Button>
        }
      >
        <Profile person={people.grace} />
      </HoverCard>
      <Switch checked={open()} onChange={(e) => open.set(e.checked)}>
        <Text>Open</Text>
      </Switch>
    </Demo>
  );
}
