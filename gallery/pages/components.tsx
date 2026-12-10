// The Components page: every component at a glance, by kind, as a card that
// opens its page. Each card holds a small live preview drawn by the library
// itself on the theme's background, so a preset or a token edit restyles
// the whole index at once; under it, the component's name and its line
// (`ui/kinds.ts`). The cards' frames and words are the site's.
//
// The previews are still pictures: a card takes the press and the keyboard
// focus, never what it shows, and the screen reader hears its name and line
// once. Loops stand still (but a spinner's and a shimmer's, which are what
// those two show), and the layers a component opens (menus, tooltips,
// toasts, hover cards) are drawn in place with their own tokens, inside the
// card, rather than opened over the page.

import { Text, View, type JSX } from "nsh";
import {
  Accordion,
  AccordionItem,
  AccordionPanel,
  AccordionTrigger,
  Alert,
  AlertDescription,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertTitle,
  Avatar,
  AvatarBadge,
  AvatarGroup,
  AvatarGroupCount,
  Badge,
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
  Button,
  ButtonGroup,
  ButtonGroupText,
  Calendar,
  Card,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
  Checkbox,
  Combobox,
  Command,
  DataTable,
  DatePicker,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  Field,
  FieldDescription,
  FieldLabel,
  Icon,
  Input,
  InputGroup,
  InputGroupAddon,
  Kbd,
  KbdGroup,
  Label,
  NumberInput,
  Pagination,
  Progress,
  RadioGroup,
  RadioGroupItem,
  ResizablePanel,
  ResizablePanelGroup,
  ScrollArea,
  Select,
  SelectionBar,
  SelectionBarAction,
  SelectionBarSeparator,
  Separator,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
  Shimmer,
  Skeleton,
  Slider,
  Spinner,
  Stepper,
  StepperItem,
  Switch,
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
  Tabs,
  TabsList,
  TabsTrigger,
  Textarea,
  ThemeScope,
  TimeField,
  Toggle,
  ToggleGroup,
  ToggleGroupItem,
  Tree,
} from "nsh-longbridge";
import { AlignCenter, AlignLeft, AlignRight, Bold, ChevronDown, ChevronLeft, ChevronRight, Italic, MousePointer2, Underline } from "nsh-icon-lucide";
import { componentPages } from "../catalog";
import { navigate } from "../router";
import { cssColor, numberOf } from "../theme";
import { Glyph } from "../ui/icons";
import { about, kinds, pageKind } from "../ui/kinds";
import { Page } from "../ui/layout";
import { columnWidth, contentWidth } from "../ui/screen";
import { DISPLAY, site } from "../ui/site";
import { focusRing } from "../ui/site-ui";

// ---------------------------------------------------------------- the theme's layers, drawn in place

/** A shadow tier of the library (`foundation`'s geometry, Tailwind's), in the theme's `shadow` color. */
function shadow(tier: number) {
  const c = (alpha: string) => `${cssColor("shadow").slice(0, 7)}${alpha}`;
  switch (Math.round(tier)) {
    case 1:
      return `0 1px 2px 0 ${c("0d")}`;
    case 2:
      return `0 1px 3px 0 ${c("1a")}, 0 1px 2px -1px ${c("1a")}`;
    case 3:
      return `0 4px 6px -1px ${c("1a")}, 0 2px 4px -2px ${c("1a")}`;
    case 4:
      return `0 10px 15px -3px ${c("1a")}, 0 4px 6px -4px ${c("1a")}`;
    default:
      return undefined;
  }
}

/** A popup's surface (a popover, a hover card, a menu), from the `popover-*` tokens. */
const popup = (padding = numberOf("popover-padding")) => ({
  padding,
  backgroundColor: cssColor("popover"),
  borderColor: cssColor("popover-border"),
  borderWidth: numberOf("border-width"),
  borderRadius: numberOf("popover-radius"),
  boxShadow: shadow(numberOf("popover-shadow")),
});

/** One row of a menu, from the `menu-*` tokens: `focus` lit as the pointer's row, `destructive` in its color. */
function MenuRow(props: { label: string; shortcut?: string; focus?: boolean; destructive?: boolean }) {
  const fg = () =>
    props.destructive
      ? cssColor("menu-item-destructive-foreground")
      : props.focus
        ? cssColor("menu-item-focus-foreground")
        : cssColor("popover-foreground");
  return (
    <View
      class="flex-row items-center justify-between"
      style={{
        height: numberOf("menu-item-height-md"),
        paddingHorizontal: numberOf("menu-item-padding-x"),
        borderRadius: numberOf("menu-item-radius"),
        backgroundColor: props.focus ? cssColor("menu-item-focus") : undefined,
      }}
    >
      <Text style={{ color: fg(), fontSize: numberOf("menu-item-font-size-md") }}>{props.label}</Text>
      <If when={props.shortcut}>
        <Text style={{ color: cssColor("menu-shortcut-foreground"), fontSize: numberOf("menu-shortcut-font-size"), letterSpacing: 1 }}>
          {props.shortcut!}
        </Text>
      </If>
    </View>
  );
}

function MenuSeparator() {
  const pad = numberOf("menu-padding");
  return <View style={{ height: 1, marginVertical: pad, marginHorizontal: -pad, backgroundColor: cssColor("menu-separator") }} />;
}

function Menu(props: { width: number; children?: JSX.Element }) {
  return <View style={{ ...popup(numberOf("menu-padding")), width: props.width }}>{props.children}</View>;
}

/** A tooltip's bubble, from the `tooltip-*` tokens. */
function Bubble(props: { children: string }) {
  return (
    <View
      class="self-center"
      style={{
        paddingHorizontal: numberOf("tooltip-padding-x"),
        paddingVertical: numberOf("tooltip-padding-y"),
        borderRadius: numberOf("tooltip-radius"),
        borderWidth: numberOf("tooltip-border-width"),
        borderColor: cssColor("tooltip-border"),
        backgroundColor: cssColor("tooltip"),
        boxShadow: shadow(numberOf("tooltip-shadow")),
      }}
    >
      <Text style={{ color: cssColor("tooltip-foreground"), fontSize: numberOf("tooltip-font-size"), lineHeight: 16 }}>{props.children}</Text>
    </View>
  );
}

/** A toast, from the `toast-*` tokens: a success, its Undo and the time it has left. */
function ToastPicture() {
  const pad = numberOf("toast-padding");
  return (
    <View
      class="w-[272px] overflow-hidden"
      style={{
        borderRadius: numberOf("toast-radius"),
        borderWidth: numberOf("border-width"),
        borderColor: cssColor("toast-border"),
        backgroundColor: cssColor("toast"),
        boxShadow: shadow(numberOf("toast-shadow")),
      }}
    >
      <View class="flex-row items-center" style={{ padding: pad, gap: numberOf("toast-gap") }}>
        <Icon name="circle-check" class="text-foreground" style={{ width: numberOf("toast-icon-size"), height: numberOf("toast-icon-size") }} />
        <View class="flex-1 gap-0.5">
          <Text style={{ color: cssColor("toast-foreground"), fontSize: numberOf("toast-font-size"), fontWeight: "500" }}>Event created</Text>
          <Text style={{ color: cssColor("toast-description-foreground"), fontSize: numberOf("toast-font-size") - 1 }}>Sunday at 9:00 AM</Text>
        </View>
        <Button size="xs" variant="outline">
          <Text>Undo</Text>
        </Button>
      </View>
      <View style={{ height: numberOf("toast-timer-height"), width: "62%", backgroundColor: cssColor("toast-timer") }} />
    </View>
  );
}

// ---------------------------------------------------------------- the previews

const fruits = [
  { value: "apple", title: "Apple" },
  { value: "banana", title: "Banana" },
  { value: "cherry", title: "Cherry" },
];

const frameworks = [
  { value: "astro", title: "Astro" },
  { value: "remix", title: "Remix" },
  { value: "next", title: "Next.js" },
];

const commands = [
  { id: "calendar", label: "Calendar", group: "Suggestions" },
  { id: "search", label: "Search emoji", group: "Suggestions" },
  { id: "settings", label: "Settings", group: "Suggestions", shortcut: "mod+s" },
];

const payments = [
  { status: "Success", email: "ken@example.com", amount: "$316.00" },
  { status: "Pending", email: "abe@example.com", amount: "$242.00" },
  { status: "Failed", email: "mia@example.com", amount: "$837.00" },
];

const files = [
  {
    id: "src",
    label: "src",
    children: [
      { id: "src/main.rs", label: "main.rs" },
      { id: "src/theme.rs", label: "theme.rs" },
    ],
  },
  { id: "Cargo.toml", label: "Cargo.toml" },
  { id: "README.md", label: "README.md" },
];

const tags = Array.from({ length: 12 }, (_, i) => `v1.2.0-beta.${12 - i}`);

/** A pane of the resizable preview: its name, muted, centered. */
function Pane(props: { label: string }) {
  return (
    <View class="flex-1 items-center justify-center">
      <Text class="text-xs text-muted-foreground">{props.label}</Text>
    </View>
  );
}

/** Each component's preview, by its page's id: small, centered, still. */
const previews: Record<string, () => JSX.Element> = {
  // ---------------------------------------------------------------- actions
  breadcrumb: () => (
    <Breadcrumb accessibilityLabel="Folders">
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink href="#">
            <Text>Home</Text>
          </BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbLink href="#">
            <Text>Components</Text>
          </BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>
            <Text>Breadcrumb</Text>
          </BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  ),
  button: () => (
    <View class="flex-row items-center gap-2">
      <Button>
        <Text>Button</Text>
      </Button>
      <Button variant="outline">
        <Text>Outline</Text>
      </Button>
      <Button variant="ghost">
        <Text>Ghost</Text>
      </Button>
    </View>
  ),
  "button-group": () => (
    <ButtonGroup accessibilityLabel="Pages">
      <Button variant="outline" iconOnly accessibilityLabel="Previous">
        <Glyph icon={ChevronLeft} />
      </Button>
      <ButtonGroupText>
        <Text>3 of 12</Text>
      </ButtonGroupText>
      <Button variant="outline" iconOnly accessibilityLabel="Next">
        <Glyph icon={ChevronRight} />
      </Button>
    </ButtonGroup>
  ),
  command: () => (
    <View class="w-[260px]">
      <Command items={commands} placeholder="Type a command…" accessibilityLabel="Commands" />
    </View>
  ),
  "context-menu": () => (
    <View>
      <Menu width={188}>
        <MenuRow label="Open" />
        <MenuRow label="Rename" focus />
        <MenuRow label="Duplicate" />
        <MenuSeparator />
        <MenuRow label="Delete" destructive />
      </Menu>
      <View class="absolute" style={{ left: -10, top: -12 }}>
        <Glyph icon={MousePointer2} size={18} class="text-foreground" />
      </View>
    </View>
  ),
  "dropdown-menu": () => (
    <View class="gap-1.5">
      <Button variant="outline" class="self-start">
        <Text>Options</Text>
        <Glyph icon={ChevronDown} size={14} />
      </Button>
      <Menu width={196}>
        <MenuRow label="Profile" shortcut="⇧⌘P" focus />
        <MenuRow label="Settings" shortcut="⌘," />
        <MenuSeparator />
        <MenuRow label="Sign out" />
      </Menu>
    </View>
  ),
  pagination: () => <Pagination size="sm" page={2} totalPages={8} accessibilityLabel="Pages" />,
  "selection-bar": () => (
    <View class="w-[272px] h-[96px]">
      <SelectionBar placement="container" size="sm" count={3} onClear={() => {}}>
        <SelectionBarAction icon="tag" label="Tags" />
        <SelectionBarAction icon="archive" label="Archive" />
        <SelectionBarSeparator />
        <SelectionBarAction icon="trash-2" iconOnly variant="destructive" label="Delete" />
      </SelectionBar>
    </View>
  ),
  stepper: () => (
    <View class="w-[300px]">
      <Stepper step={2} accessibilityLabel="Steps">
        <StepperItem step={1}>Account</StepperItem>
        <StepperItem step={2}>Shipping</StepperItem>
        <StepperItem step={3}>Payment</StepperItem>
      </Stepper>
    </View>
  ),
  tabs: () => (
    <Tabs value="account">
      <TabsList accessibilityLabel="Settings">
        <TabsTrigger value="account">Account</TabsTrigger>
        <TabsTrigger value="password">Password</TabsTrigger>
        <TabsTrigger value="billing">Billing</TabsTrigger>
      </TabsList>
    </Tabs>
  ),
  toggle: () => (
    <View class="flex-row items-center gap-1">
      <Toggle pressed accessibilityLabel="Bold">
        <Glyph icon={Bold} />
      </Toggle>
      <Toggle accessibilityLabel="Italic">
        <Glyph icon={Italic} />
      </Toggle>
      <Toggle accessibilityLabel="Underline">
        <Glyph icon={Underline} />
      </Toggle>
    </View>
  ),
  "toggle-group": () => (
    <ToggleGroup variant="outline" value={["left"]} accessibilityLabel="Alignment">
      <ToggleGroupItem value="left" accessibilityLabel="Left">
        <Glyph icon={AlignLeft} />
      </ToggleGroupItem>
      <ToggleGroupItem value="center" accessibilityLabel="Center">
        <Glyph icon={AlignCenter} />
      </ToggleGroupItem>
      <ToggleGroupItem value="right" accessibilityLabel="Right">
        <Glyph icon={AlignRight} />
      </ToggleGroupItem>
    </ToggleGroup>
  ),

  // ---------------------------------------------------------------- forms
  calendar: () => <Calendar size="xs" value="2026-12-18" class="rounded-lg border border-border" style={{ transform: "scale(0.84)" }} />,
  checkbox: () => (
    <View class="gap-3">
      <Checkbox checked>
        <Text>Accept terms and conditions</Text>
      </Checkbox>
      <Checkbox checked={false}>
        <Text>Email me about updates</Text>
      </Checkbox>
    </View>
  ),
  combobox: () => <Combobox class="w-[240px]" multiple items={frameworks} value={["astro", "remix"]} accessibilityLabel="Frameworks" />,
  "date-picker": () => <DatePicker class="w-[220px]" value="2026-12-18" accessibilityLabel="Due date" />,
  field: () => (
    <Field class="w-[240px]">
      <FieldLabel>
        <Text>Email</Text>
      </FieldLabel>
      <Input value="ada@example.com" accessibilityLabel="Email" />
      <FieldDescription>
        <Text>We never share it.</Text>
      </FieldDescription>
    </Field>
  ),
  input: () => (
    <View class="w-[240px] gap-3">
      <Input value="Ada Lovelace" accessibilityLabel="Name" />
      <Input placeholder="you@example.com" accessibilityLabel="Email" />
    </View>
  ),
  "input-group": () => (
    <InputGroup class="w-[240px]">
      <InputGroupAddon>
        <Icon name="search" />
      </InputGroupAddon>
      <Input placeholder="Search" accessibilityLabel="Search" />
      <InputGroupAddon align="inlineEnd">
        <Kbd>
          <Text>⌘K</Text>
        </Kbd>
      </InputGroupAddon>
    </InputGroup>
  ),
  label: () => (
    <View class="w-[240px] gap-2">
      <Label>
        <Text>Project name</Text>
      </Label>
      <Input value="Northwind" accessibilityLabel="Project name" />
    </View>
  ),
  "number-input": () => <NumberInput class="w-32" value={2} min={1} max={99} accessibilityLabel="Quantity" />,
  "radio-group": () => (
    <RadioGroup value="comfortable" accessibilityLabel="Density">
      <RadioGroupItem value="default">
        <Text>Default</Text>
      </RadioGroupItem>
      <RadioGroupItem value="comfortable">
        <Text>Comfortable</Text>
      </RadioGroupItem>
      <RadioGroupItem value="compact">
        <Text>Compact</Text>
      </RadioGroupItem>
    </RadioGroup>
  ),
  select: () => <Select class="w-[200px]" items={fruits} value="banana" accessibilityLabel="Fruit" />,
  slider: () => (
    <View class="w-[240px] gap-3">
      <View class="flex-row justify-between">
        <Text class="text-sm font-medium text-foreground">Volume</Text>
        <Text class="text-sm text-muted-foreground">60</Text>
      </View>
      <Slider value={60} max={100} accessibilityLabel="Volume" />
    </View>
  ),
  switch: () => (
    <View class="gap-3">
      <Switch checked>
        <Text>Wi-Fi</Text>
      </Switch>
      <Switch checked={false}>
        <Text>Airplane mode</Text>
      </Switch>
    </View>
  ),
  textarea: () => (
    <Textarea
      class="w-[240px]"
      value="The new release looks great. One thing: the date picker opens behind the sheet."
      accessibilityLabel="Feedback"
    />
  ),
  "time-field": () => <TimeField value="09:30" accessibilityLabel="Reminder" />,

  // ---------------------------------------------------------------- overlays
  "alert-dialog": () => (
    <AlertDialogContent size="sm" class="w-[272px]">
      <AlertDialogHeader>
        <AlertDialogTitle>
          <Text>Delete this project?</Text>
        </AlertDialogTitle>
        <AlertDialogDescription>
          <Text>This can't be undone.</Text>
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>
          <Text>Cancel</Text>
        </AlertDialogCancel>
        <AlertDialogAction>
          <Text>Delete</Text>
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  ),
  dialog: () => (
    <DialogContent class="w-[272px]">
      <DialogHeader>
        <DialogTitle>
          <Text>Edit profile</Text>
        </DialogTitle>
        <DialogDescription>
          <Text>Changes are saved to your account.</Text>
        </DialogDescription>
      </DialogHeader>
      <DialogFooter>
        <DialogClose>
          <Text>Cancel</Text>
        </DialogClose>
        <Button>
          <Text>Save</Text>
        </Button>
      </DialogFooter>
    </DialogContent>
  ),
  "hover-card": () => (
    <View class="items-center gap-2">
      <Text class="text-sm font-medium text-foreground underline">@nsh</Text>
      <View class="w-[248px] flex-row gap-3" style={popup()}>
        <Avatar name="Native Shell" />
        <View class="flex-1 gap-1">
          <Text style={{ color: cssColor("popover-foreground"), fontSize: 14, fontWeight: "600" }}>@nsh</Text>
          <Text style={{ color: cssColor("popover-description-foreground"), fontSize: 13, lineHeight: 18 }}>
            One native UI framework, every platform.
          </Text>
        </View>
      </View>
    </View>
  ),
  popover: () => (
    <View class="items-center gap-2">
      <Button variant="outline">
        <Text>Dimensions</Text>
      </Button>
      <View class="w-[232px] gap-3" style={popup()}>
        <View class="gap-1">
          <Text style={{ color: cssColor("popover-foreground"), fontSize: 14, fontWeight: "600" }}>Dimensions</Text>
          <Text style={{ color: cssColor("popover-description-foreground"), fontSize: 13 }}>Set the layer's size.</Text>
        </View>
        <View class="flex-row items-center gap-3">
          <Text class="w-12 text-sm text-foreground">Width</Text>
          <Input class="flex-1" size="sm" value="100%" accessibilityLabel="Width" />
        </View>
      </View>
    </View>
  ),
  sheet: () => (
    <View class="absolute inset-0 items-end bg-muted/40">
      <SheetContent class="h-full w-[200px]">
        <SheetHeader>
          <SheetTitle>
            <Text>Edit profile</Text>
          </SheetTitle>
          <SheetDescription>
            <Text>Make changes here.</Text>
          </SheetDescription>
        </SheetHeader>
      </SheetContent>
    </View>
  ),
  toast: () => <ToastPicture />,
  tooltip: () => (
    <View class="items-center gap-2">
      <Bubble>Add to library</Bubble>
      <Button variant="outline">
        <Text>Hover</Text>
      </Button>
    </View>
  ),

  // ---------------------------------------------------------------- display
  accordion: () => (
    <Accordion value={["shipping"]} class="w-[272px]">
      <AccordionItem value="shipping">
        <AccordionTrigger>Shipping options</AccordionTrigger>
        <AccordionPanel>Standard, express and overnight.</AccordionPanel>
      </AccordionItem>
      <AccordionItem value="returns">
        <AccordionTrigger>Return policy</AccordionTrigger>
        <AccordionPanel>Returns within 30 days.</AccordionPanel>
      </AccordionItem>
    </Accordion>
  ),
  alert: () => (
    <Alert icon="circle-check" role="none" class="w-[272px]">
      <AlertTitle>
        <Text>Changes saved</Text>
      </AlertTitle>
      <AlertDescription>
        <Text>Your profile is up to date.</Text>
      </AlertDescription>
    </Alert>
  ),
  avatar: () => (
    <View class="flex-row items-center gap-6">
      <Avatar name="Ada Lovelace" size="lg">
        <AvatarBadge style={{ backgroundColor: cssColor("success") }} />
      </Avatar>
      <AvatarGroup
        size="lg"
        limit={3}
        total={8}
        accessibilityLabel="Team"
        overflow={
          <AvatarGroupCount>
            <Text>+5</Text>
          </AvatarGroupCount>
        }
      >
        <Avatar name="Mia Chen" />
        <Avatar name="Leo Park" />
        <Avatar name="Zoe Ruiz" />
      </AvatarGroup>
    </View>
  ),
  badge: () => (
    <View class="flex-row flex-wrap items-center justify-center gap-2">
      <Badge>
        <Text>Badge</Text>
      </Badge>
      <Badge variant="secondary">
        <Text>Secondary</Text>
      </Badge>
      <Badge variant="outline">
        <Text>Outline</Text>
      </Badge>
      <Badge variant="destructive">
        <Text>Overdue</Text>
      </Badge>
    </View>
  ),
  card: () => (
    <Card class="w-[248px]">
      <CardHeader>
        <CardTitle>
          <Text>Storage</Text>
        </CardTitle>
        <CardDescription>
          <Text>72 GB of 100 GB used.</Text>
        </CardDescription>
      </CardHeader>
      <CardFooter>
        <Button size="sm" variant="outline">
          <Text>Manage</Text>
        </Button>
      </CardFooter>
    </Card>
  ),
  "data-table": () => (
    <DataTable
      class="h-[146px] w-[288px]"
      accessibilityLabel="Payments"
      columns={[
        { key: "email", title: "Email", grow: 1 },
        { key: "amount", title: "Amount", align: "end", width: 108, sortable: true },
      ]}
      data={payments}
      sort={{ key: "amount", direction: "descending" }}
    />
  ),
  empty: () => (
    <Empty class="p-0">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <Icon name="archive" />
        </EmptyMedia>
        <EmptyTitle>
          <Text>No projects yet</Text>
        </EmptyTitle>
        <EmptyDescription>
          <Text>Create one to get started.</Text>
        </EmptyDescription>
      </EmptyHeader>
    </Empty>
  ),
  kbd: () => (
    <View class="flex-row items-center gap-4">
      <KbdGroup>
        <Kbd>
          <Text>⌘</Text>
        </Kbd>
        <Kbd>
          <Text>K</Text>
        </Kbd>
      </KbdGroup>
      <KbdGroup>
        <Kbd>
          <Text>Ctrl</Text>
        </Kbd>
        <Kbd>
          <Text>Shift</Text>
        </Kbd>
        <Kbd>
          <Text>P</Text>
        </Kbd>
      </KbdGroup>
    </View>
  ),
  progress: () => (
    <View class="w-[240px] gap-3">
      <View class="flex-row justify-between">
        <Text class="text-sm font-medium text-foreground">Uploading</Text>
        <Text class="text-sm text-muted-foreground">66%</Text>
      </View>
      <Progress value={66} accessibilityLabel="Uploading" />
    </View>
  ),
  resizable: () => (
    <View class="h-[136px] w-[272px] overflow-hidden rounded-lg border border-border">
      <ResizablePanelGroup handleThumb handleAccessibilityLabel="Sidebar width">
        <ResizablePanel preferredSize={96}>
          <Pane label="Sidebar" />
        </ResizablePanel>
        <ResizablePanel>
          <Pane label="Content" />
        </ResizablePanel>
      </ResizablePanelGroup>
    </View>
  ),
  "scroll-area": () => (
    <ScrollArea class="h-[150px] w-[200px] rounded-md border border-border" mode="always">
      <View class="px-4 py-3">
        <Text class="mb-3 text-sm font-medium text-foreground">Tags</Text>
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
  ),
  separator: () => (
    <View class="w-[240px] gap-3">
      <View class="gap-1">
        <Text class="text-sm font-medium text-foreground">Native Shell</Text>
        <Text class="text-sm text-muted-foreground">One UI framework, every platform.</Text>
      </View>
      <Separator />
      <View class="h-5 flex-row items-center gap-3">
        <Text class="text-sm text-foreground">Blog</Text>
        <Separator orientation="vertical" />
        <Text class="text-sm text-foreground">Docs</Text>
        <Separator orientation="vertical" />
        <Text class="text-sm text-foreground">Source</Text>
      </View>
    </View>
  ),
  shimmer: () => (
    <Shimmer class="text-lg font-medium">Thinking it through…</Shimmer>
  ),
  skeleton: () => (
    <View class="w-[240px] flex-row items-center gap-4">
      <Skeleton class="size-12 rounded-full" />
      <View class="flex-1 gap-2">
        <Skeleton class="h-4 w-full" />
        <Skeleton class="h-4 w-3/4" />
      </View>
    </View>
  ),
  spinner: () => (
    <View class="flex-row items-center gap-4">
      <Spinner class="size-6" />
      <Button variant="outline" disabled>
        <Spinner />
        <Text>Please wait</Text>
      </Button>
    </View>
  ),
  table: () => (
    <View class="w-[272px]">
      <Table accessibilityLabel="Invoices">
        <TableHeader>
          <TableRow>
            <TableHead>
              <Text>Invoice</Text>
            </TableHead>
            <TableHead>
              <Text>Status</Text>
            </TableHead>
            <TableHead class="items-end">
              <Text>Amount</Text>
            </TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {[
            ["INV001", "Paid", "$250.00"],
            ["INV002", "Pending", "$150.00"],
            ["INV003", "Unpaid", "$350.00"],
          ].map(([id, status, amount]) => (
            <TableRow>
              <TableCell>
                <Text class="font-medium">{id}</Text>
              </TableCell>
              <TableCell>
                <Text>{status}</Text>
              </TableCell>
              <TableCell class="items-end">
                <Text>{amount}</Text>
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </View>
  ),
  tree: () => (
    <Tree
      class="h-[150px] w-[200px]"
      size="sm"
      items={files}
      expanded={["src"]}
      selected="src/main.rs"
      accessibilityLabel="Files"
    />
  ),
};

/**
 * Loops stand still in the previews, and what enters with a motion is
 * already there: a page of 51 previews draws once and is done. Spinner and
 * Shimmer keep theirs: their motion is what they show.
 */
const still: Record<string, string> = {
  "skeleton-animate": "0",
  "progress-animate": "0",
  "selection-bar-animate": "0",
};

/** A preview's height: every card's the same. */
const PREVIEW = 228;
const RADIUS = 14;
const GAP = 20;

/** The previews whose ground is the dimmed page under a modal layer. */
const dimmed = new Set(["alert-dialog", "dialog", "sheet"]);

function ComponentCard(props: { id: string; label: string; width: number }) {
  const s = () => site();
  const line = about[props.id]?.[1] ?? "";
  const preview = previews[props.id];
  const inner = RADIUS - 1;
  return (
    <View
      class={`overflow-hidden ${focusRing}`}
      style={{
        width: props.width,
        borderRadius: RADIUS,
        borderWidth: 1,
        borderColor: s().border,
        backgroundColor: s().card,
        boxShadow: "0 1px 2px #0000000a, 0 4px 16px -8px #00000014",
        cursor: "pointer",
      }}
      hoverStyle={{ borderColor: s().input, boxShadow: "0 1px 2px #0000000f, 0 12px 28px -12px #00000033" }}
      role="link"
      accessibilityLabel={props.label}
      accessibilityHint={line}
      onPress={() => navigate(props.id)}
    >
      <View
        class={`items-center justify-center overflow-hidden ${dimmed.has(props.id) ? "bg-muted/40" : "bg-background"}`}
        style={{
          height: PREVIEW,
          padding: 12,
          borderTopLeftRadius: inner,
          borderTopRightRadius: inner,
          borderBottomWidth: 1,
          borderColor: s().line,
          pointerEvents: "none",
        }}
        accessibilityElementsHidden
        accessibilityState={{ disabled: true }}
      >
        {preview ? preview() : null}
      </View>
      <View class="gap-1" style={{ paddingHorizontal: 18, paddingTop: 14, paddingBottom: 16 }}>
        <Text style={{ fontFamily: DISPLAY, color: s().ink, fontSize: 15, lineHeight: 20, fontWeight: "600", letterSpacing: -0.2 }}>
          {props.label}
        </Text>
        <Text class="truncate" style={{ color: s().muted, fontSize: 13.5, lineHeight: 20 }}>
          {line}
        </Text>
      </View>
    </View>
  );
}

/** A kind's heading: its name, the count beside it in the faint ink. */
function KindHeading(props: { kind: string; count: number }) {
  return (
    <View class="flex-row items-baseline gap-2.5">
      <Text style={{ fontFamily: DISPLAY, color: site().ink, fontSize: 22, lineHeight: 28, fontWeight: "600", letterSpacing: -0.5 }}>
        {props.kind}
      </Text>
      <Text style={{ fontFamily: DISPLAY, color: site().faint, fontSize: 22, lineHeight: 28, fontWeight: "400", letterSpacing: -0.5 }}>
        {String(props.count)}
      </Text>
    </View>
  );
}

export function ComponentsPage() {
  const columns = () => {
    const w = contentWidth(true);
    return w >= 880 ? 3 : w >= 560 ? 2 : 1;
  };
  const width = () => columnWidth(contentWidth(true), columns(), GAP);
  const groups = kinds.map((k) => ({ kind: k, pages: componentPages.filter((p) => pageKind(p.id) === k) }));
  return (
    <Page
      eyebrow="Overview"
      title="Components"
      description={`${componentPages.length} components, by what they do. Every preview is the component itself, drawn by the theme: pick another one in the Theme menu and they all follow.`}
    >
      <ThemeScope tokens={still}>
        <View class="gap-16">
          {groups.map((g) => (
            <View class="gap-6">
              <KindHeading kind={g.kind} count={g.pages.length} />
              <View class="flex-row flex-wrap" style={{ gap: GAP }}>
                {g.pages.map((p) => (
                  <ComponentCard id={p.id} label={p.label} width={width()} />
                ))}
              </View>
            </View>
          ))}
        </View>
      </ThemeScope>
    </Page>
  );
}
