// The ButtonGroup page: an editor's header, related actions, split buttons,
// a field and its button, a select with its label, sizes and a column.

import { signal, Text, View } from "nsh";
import {
  Button,
  ButtonGroup,
  ButtonGroupSeparator,
  ButtonGroupText,
  type ButtonVariant,
  DropdownMenu,
  DropdownMenuItem,
  Input,
  Select,
  type Size,
} from "nsh-longbridge";
import { Demo, Demos, Page, Row, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sizes: Size[] = ["xs", "sm", "md", "lg"];

const orders = [
  { value: "newest", title: "Newest" },
  { value: "oldest", title: "Oldest" },
  { value: "name", title: "Name" },
];

const currencies = [
  { value: "usd", title: "USD" },
  { value: "eur", title: "EUR" },
  { value: "hkd", title: "HKD" },
];

export function ButtonGroupPage() {
  return (
    <Page
      eyebrow="Components"
      title="Button Group"
      description="Related buttons, a split button, a field and its action joined into one row or column: the outer corners shared, one line between items."
    >
      <Demo hero>
        <HeaderDemo />
      </Demo>

      <Section
        title="Related actions"
        description="Each item keeps its own variant, Tab stop and name; the group names the set for screen readers."
      >
        <Demos>
          <Demo label="outline">
            <ButtonGroup accessibilityLabel="History">
              <Button variant="outline">
                <Text>Undo</Text>
              </Button>
              <Button variant="outline">
                <Text>Redo</Text>
              </Button>
              <Button variant="outline">
                <Text>History</Text>
              </Button>
            </ButtonGroup>
          </Demo>
          <Demo label="With a count between">
            <PagerDemo />
          </Demo>
        </Demos>
      </Section>

      <Section
        title="Split buttons"
        description="The main action and a chevron that opens a menu of the others. Between two fills, a separator keeps them apart; outline buttons share their edge instead."
      >
        <Demos>
          {(["default", "secondary", "outline"] as ButtonVariant[]).map((variant) => (
            <Demo label={variant}>
              <SplitDemo variant={variant} />
            </Demo>
          ))}
        </Demos>
      </Section>

      <Section
        title="Fields and selects"
        description="An Input fills the room its buttons leave in a group given a width; a Select and a ButtonGroupText join the row at the same height."
      >
        <Demos>
          <Demo label="A search field and its button">
            <ButtonGroup class="w-full max-w-80" accessibilityLabel="Search">
              <Input placeholder="Search issues…" accessibilityLabel="Search issues" />
              <Button variant="outline" iconOnly icon="search" accessibilityLabel="Search" />
            </ButtonGroup>
          </Demo>
          <Demo label="An amount and its currency">
            <AmountDemo />
          </Demo>
          <Demo label="A label, a select and a button">
            <SortDemo />
          </Demo>
        </Demos>
      </Section>

      <Section title="Sizes" description="Give every item the group's size: a Button, an Input, a Select and a ButtonGroupText of one size are one height.">
        <Demo class="items-stretch">
          {sizes.map((size) => (
            <Row label={size}>
              <ButtonGroup accessibilityLabel={`Zoom, ${size}`}>
                <Button size={size} variant="outline" iconOnly icon="minus" accessibilityLabel="Zoom out" />
                <ButtonGroupText size={size}>100%</ButtonGroupText>
                <Button size={size} variant="outline" iconOnly icon="plus" accessibilityLabel="Zoom in" />
              </ButtonGroup>
              <ButtonGroup accessibilityLabel={`Copy link, ${size}`}>
                <Input size={size} class="w-44" defaultValue="https://example.com" accessibilityLabel="Link" readonly />
                <Button size={size} variant="outline" icon="copy">
                  <Text>Copy</Text>
                </Button>
              </ButtonGroup>
            </Row>
          ))}
        </Demo>
      </Section>

      <Section title="Vertical" description="A column as wide as its widest item, rounded at its top and bottom.">
        <Demo row>
          <ButtonGroup orientation="vertical" accessibilityLabel="Zoom">
            <Button variant="outline" iconOnly icon="plus" accessibilityLabel="Zoom in" />
            <Button variant="outline" iconOnly icon="minus" accessibilityLabel="Zoom out" />
          </ButtonGroup>
          <ButtonGroup orientation="vertical" accessibilityLabel="Arrange">
            <Button variant="outline">
              <Text>Bring forward</Text>
            </Button>
            <Button variant="outline">
              <Text>Send backward</Text>
            </Button>
            <Button variant="outline">
              <Text>Align</Text>
            </Button>
          </ButtonGroup>
        </Demo>
      </Section>

      <TokensSection
        prefix="button-group"
        component="Button Group"
        note="Its items read their own tokens (Button's, Input's, Select's)."
      />
    </Page>
  );
}

function HeaderDemo() {
  const saved = signal("Draft");
  return (
    <View class="w-full max-w-[560px] flex-row items-center gap-3 rounded-xl border border-border bg-card p-3">
      <Text class="flex-1 text-sm font-medium text-foreground">{`Quarterly report · ${saved()}`}</Text>
      <ButtonGroup accessibilityLabel="Navigate">
        <Button variant="outline" size="sm" iconOnly icon="chevron-left" accessibilityLabel="Previous" />
        <Button variant="outline" size="sm" iconOnly icon="chevron-right" accessibilityLabel="Next" />
      </ButtonGroup>
      <ButtonGroup accessibilityLabel="Save">
        <Button size="sm" onPress={() => saved.set("Saved")}>
          <Text>Save</Text>
        </Button>
        <ButtonGroupSeparator />
        <DropdownMenu
          align="end"
          trigger={<Button size="sm" iconOnly icon="chevron-down" accessibilityLabel="More save options" />}
        >
          <DropdownMenuItem onSelect={() => saved.set("Saved as a copy")}>
            <Text>Save a copy</Text>
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => saved.set("Saved as a template")}>
            <Text>Save as template</Text>
          </DropdownMenuItem>
        </DropdownMenu>
      </ButtonGroup>
    </View>
  );
}

function PagerDemo() {
  const page = signal(3);
  return (
    <ButtonGroup accessibilityLabel="Pages">
      <Button
        variant="outline"
        iconOnly
        icon="chevron-left"
        accessibilityLabel="Previous page"
        disabled={page() <= 1}
        onPress={() => page.set(page() - 1)}
      />
      <ButtonGroupText>{`${page()} of 12`}</ButtonGroupText>
      <Button
        variant="outline"
        iconOnly
        icon="chevron-right"
        accessibilityLabel="Next page"
        disabled={page() >= 12}
        onPress={() => page.set(page() + 1)}
      />
    </ButtonGroup>
  );
}

function SplitDemo(props: { variant: ButtonVariant }) {
  const filled = props.variant !== "outline";
  return (
    <ButtonGroup accessibilityLabel={`Merge, ${props.variant}`}>
      <Button variant={props.variant}>
        <Text>Merge</Text>
      </Button>
      {filled ? <ButtonGroupSeparator /> : null}
      <DropdownMenu
        align="end"
        trigger={<Button variant={props.variant} iconOnly icon="chevron-down" accessibilityLabel="Merge options" />}
      >
        <DropdownMenuItem>
          <Text>Squash and merge</Text>
        </DropdownMenuItem>
        <DropdownMenuItem>
          <Text>Rebase and merge</Text>
        </DropdownMenuItem>
      </DropdownMenu>
    </ButtonGroup>
  );
}

function AmountDemo() {
  const currency = signal("usd");
  return (
    <ButtonGroup class="w-full max-w-72" accessibilityLabel="Amount">
      <Input placeholder="0.00" keyboardType="decimal-pad" accessibilityLabel="Amount" />
      <Select items={currencies} value={currency()} onChange={(e) => currency.set(e.value ?? currency())} accessibilityLabel="Currency" />
    </ButtonGroup>
  );
}

function SortDemo() {
  const order = signal("newest");
  return (
    <ButtonGroup accessibilityLabel="Sort">
      <ButtonGroupText>Sort by</ButtonGroupText>
      <Select items={orders} value={order()} onChange={(e) => order.set(e.value ?? order())} accessibilityLabel="Sort by" />
      <Button variant="outline">
        <Text>Apply</Text>
      </Button>
    </ButtonGroup>
  );
}
