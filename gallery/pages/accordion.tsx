// The Accordion page: an FAQ, one open at a time or several, disabled items,
// rich content, a card around each item and scoped tokens.

import { signal, Text, View } from "nsh";
import { Accordion, AccordionItem, AccordionPanel, AccordionTrigger, Badge, Button, Switch, ThemeScope } from "nsh-longbridge";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const faq = [
  {
    value: "shipping",
    title: "What are your shipping options?",
    answer: "Standard delivery takes 5–7 business days, express 2–3. Orders over $50 ship free.",
  },
  {
    value: "returns",
    title: "What is your return policy?",
    answer: "Return any item within 30 days in its original packaging for a full refund.",
  },
  {
    value: "support",
    title: "How do I reach support?",
    answer: "Write to us from the Help menu; we answer within one business day.",
  },
];

const filters = [
  { value: "price", title: "Price", options: ["Under $25", "$25 to $50", "Over $50"] },
  { value: "brand", title: "Brand", options: ["Acme", "Globex", "Initech"] },
  { value: "rating", title: "Rating", options: ["4 stars and up", "3 stars and up"] },
];

export function AccordionPage() {
  return (
    <Page
      eyebrow="Components"
      title="Accordion"
      description="Stacked sections that expand and collapse under their titles: one open at a time, or several. The chevron turns and the content's height grows as one opens."
    >
      <Demo hero>
        <View class="w-full max-w-[480px]">
          <Faq open={["shipping"]} />
        </View>
      </Demo>

      <Section
        title="One or several"
        description="Without multiple, opening an item closes the one that was open, and pressing an open item closes it. With multiple, each opens and closes on its own."
      >
        <Demos>
          <Demo label="One at a time">
            <View class="w-[320px]">
              <Faq open={["returns"]} />
            </View>
          </Demo>
          <Demo label="multiple">
            <View class="w-[320px]">
              <Filters />
            </View>
          </Demo>
        </Demos>
      </Section>

      <Section title="Disabled" description="A disabled item keeps its state and takes no presses; disabled on the accordion disables every item.">
        <Demos>
          <Demo label="One item">
            <View class="w-[320px]">
              <Faq open={[]} disabled="support" />
            </View>
          </Demo>
          <Demo label="The accordion">
            <View class="w-[320px]">
              <Faq open={["shipping"]} all />
            </View>
          </Demo>
        </Demos>
      </Section>

      <Section title="Rich content" description="Titles take icons and badges beside their words; the content is any layout, its padding and gaps set with class.">
        <Demo>
          <View class="w-full max-w-[480px]">
            <Settings />
          </View>
        </Demo>
      </Section>

      <Section title="Cards and scoped tokens" description="A card around each item is the app's class; tokens in a ThemeScope reshape the rows.">
        <Demos>
          <Demo label="class on each item">
            <View class="w-[320px]">
              <Carded />
            </View>
          </Demo>
          <Demo label="accordion-trigger-padding-y 10, accordion-trigger-icon-foreground primary">
            <ThemeScope tokens={{ "accordion-trigger-padding-y": "10px", "accordion-trigger-icon-foreground": "#2563eb" }}>
              <View class="w-[320px]">
                <Faq open={["shipping"]} />
              </View>
            </ThemeScope>
          </Demo>
        </Demos>
      </Section>

      <TokensSection prefix="accordion" component="Accordion" note="Its text is foreground." />
    </Page>
  );
}

function Faq(props: { open: string[]; disabled?: string; all?: boolean }) {
  const open = signal(props.open);
  return (
    <Accordion value={open()} onChange={({ value }) => open.set(value)} disabled={props.all ?? false}>
      {faq.map((q) => (
        <AccordionItem value={q.value} disabled={q.value === props.disabled}>
          <AccordionTrigger>
            <Text>{q.title}</Text>
          </AccordionTrigger>
          <AccordionPanel>
            <Text class="text-muted-foreground">{q.answer}</Text>
          </AccordionPanel>
        </AccordionItem>
      ))}
    </Accordion>
  );
}

function Filters() {
  const open = signal(["price", "brand"]);
  return (
    <Accordion multiple value={open()} onChange={({ value }) => open.set(value)}>
      {filters.map((f) => (
        <AccordionItem value={f.value}>
          <AccordionTrigger>
            <Text>{f.title}</Text>
          </AccordionTrigger>
          <AccordionPanel class="gap-2">
            {f.options.map((o) => (
              <Text class="text-muted-foreground">{o}</Text>
            ))}
          </AccordionPanel>
        </AccordionItem>
      ))}
    </Accordion>
  );
}

function Settings() {
  const open = signal(["notifications"]);
  const email = signal(true);
  const push = signal(false);
  return (
    <Accordion value={open()} onChange={({ value }) => open.set(value)}>
      <AccordionItem value="notifications">
        <AccordionTrigger>
          <Text>Notifications</Text>
        </AccordionTrigger>
        <AccordionPanel class="gap-4">
          <View class="flex-row items-center justify-between gap-4">
            <View class="flex-1 gap-0.5">
              <Text class="font-medium">Email</Text>
              <Text class="text-muted-foreground">A summary of the day's activity.</Text>
            </View>
            <Switch checked={email()} onChange={(e) => email.set(e.checked)} accessibilityLabel="Email" />
          </View>
          <View class="flex-row items-center justify-between gap-4">
            <View class="flex-1 gap-0.5">
              <Text class="font-medium">Push</Text>
              <Text class="text-muted-foreground">Mentions and replies, as they come.</Text>
            </View>
            <Switch checked={push()} onChange={(e) => push.set(e.checked)} accessibilityLabel="Push" />
          </View>
        </AccordionPanel>
      </AccordionItem>
      <AccordionItem value="billing">
        <AccordionTrigger>
          <Text>Billing</Text>
          <Badge variant="secondary">
            <Text>Pro</Text>
          </Badge>
        </AccordionTrigger>
        <AccordionPanel class="items-start gap-3">
          <Text class="text-muted-foreground">Your plan renews on 1 January. Change it or the card it is paid with at any time.</Text>
          <Button size="sm" variant="outline">
            <Text>Manage plan</Text>
          </Button>
        </AccordionPanel>
      </AccordionItem>
    </Accordion>
  );
}

function Carded() {
  const open = signal(["shipping"]);
  return (
    <Accordion value={open()} onChange={({ value }) => open.set(value)} class="gap-2">
      {faq.map((q) => (
        <AccordionItem value={q.value} class="rounded-lg border border-border px-4 last:border-b">
          <AccordionTrigger>
            <Text>{q.title}</Text>
          </AccordionTrigger>
          <AccordionPanel>
            <Text class="text-muted-foreground">{q.answer}</Text>
          </AccordionPanel>
        </AccordionItem>
      ))}
    </Accordion>
  );
}
