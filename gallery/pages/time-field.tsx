// The TimeField page: a reminder's time in a form, sizes beside fields and
// buttons, the clocks and precisions, states, a time held to a range in a
// Field, both appearances side by side.

import { signal, Text, View } from "nsh";
import {
  Button,
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
  Input,
  Label,
  type Size,
  ThemeScope,
  TimeField,
} from "nsh-longbridge";
import { Demo, Demos, Page, Row, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sizes: Size[] = ["xs", "sm", "md", "lg"];

const states: { label: string; note: string; value: string; invalid?: boolean; disabled?: boolean }[] = [
  { label: "Starts", note: "At rest", value: "09:30" },
  { label: "Ends", note: "Invalid", value: "08:15", invalid: true },
  { label: "Lunch", note: "Disabled", value: "12:00", disabled: true },
];

export function TimeFieldPage() {
  return (
    <Page
      eyebrow="Components"
      title="Time Field"
      description="A time of day typed or stepped a segment at a time: digits, Up and Down, Left and Right, a and p for AM and PM. Hours and minutes, optional seconds, 12- or 24-hour as the user reads times; the field look of an Input."
    >
      <Demo hero>
        <ReminderForm />
      </Demo>

      <Section
        title="Sizes"
        description="Height, text and padding are an Input's of the same size, so a time field, a field and a button line up."
      >
        <Demo class="items-stretch">
          {sizes.map((size) => (
            <Row label={size}>
              <TimeField size={size} defaultValue="09:30" hourCycle="h23" accessibilityLabel={`Time, ${size}`} />
              <View class="flex-1 min-w-32 max-w-48">
                <Input size={size} placeholder="Title" accessibilityLabel={`Title, ${size}`} />
              </View>
              <Button size={size} variant="outline">
                <Text>Add</Text>
              </Button>
            </Row>
          ))}
        </Demo>
      </Section>

      <Section
        title="Clocks and precision"
        description="hourCycle counts the hours, the user's way when left out; precision adds the seconds. The value is 24-hour whatever the field shows."
      >
        <Demos>
          <Demo label='hourCycle="h23"'>
            <TimeField defaultValue="18:45" hourCycle="h23" accessibilityLabel="24-hour" />
          </Demo>
          <Demo label='hourCycle="h12"'>
            <TimeField defaultValue="18:45" hourCycle="h12" accessibilityLabel="12-hour" />
          </Demo>
          <Demo label='precision="second"'>
            <TimeField defaultValue="00:05:30" precision="second" hourCycle="h23" accessibilityLabel="Interval" />
          </Demo>
        </Demos>
      </Section>

      <Section
        title="States"
        description="No hover. Focus draws the ring outside the field (on touch screens the edge alone) and lights the segment the keys edit. Invalid turns the edge and the ring destructive; disabled dims."
      >
        <Demo class="items-stretch">
          <View class="w-full flex-row flex-wrap gap-x-8 gap-y-6">
            {states.map((s) => (
              <View class="min-w-40 gap-2">
                <Label disabled={s.disabled}>
                  <Text>{s.label}</Text>
                </Label>
                <TimeField
                  defaultValue={s.value}
                  hourCycle="h23"
                  invalid={s.invalid}
                  disabled={s.disabled}
                  accessibilityLabel={s.label}
                />
                <Text class="text-xs text-muted-foreground">{s.note}</Text>
              </View>
            ))}
          </View>
        </Demo>
      </Section>

      <Section
        title="A range, in a Field"
        description="min and max hold a step and a typed time; the Field's error makes it invalid and describes it to screen readers."
      >
        <Demo>
          <OpeningHours />
        </Demo>
      </Section>

      <Section title="Light and dark" description="Dark has its own fill (input at 30%) and edge, not an inverted light.">
        <Demos>
          <Demo label="Light">
            <ThemeScope appearance="light" surface class="rounded-lg p-6 gap-3">
              <Sample />
            </ThemeScope>
          </Demo>
          <Demo label="Dark">
            <ThemeScope appearance="dark" surface class="rounded-lg p-6 gap-3">
              <Sample />
            </ThemeScope>
          </Demo>
        </Demos>
      </Section>

      <TokensSection
        prefix="time-field"
        component="Time Field"
        note="The field reads the input tokens (Input's page); Date Picker's time row derives its segment highlight from these."
      />
    </Page>
  );
}

/** A reminder: its title and its time, the time controlled. */
function ReminderForm() {
  const time = signal("08:30");
  return (
    <View class="w-full max-w-80 gap-4">
      <Field>
        <FieldLabel>
          <Text>Daily reminder</Text>
        </FieldLabel>
        <TimeField value={time()} onChange={({ value }) => time.set(value)} accessibilityLabel="Daily reminder" />
        <FieldDescription>
          <Text>{`Every day at ${time()}.`}</Text>
        </FieldDescription>
      </Field>
      <View class="flex-row gap-2">
        <Button>
          <Text>Save</Text>
        </Button>
        <Button variant="outline" onPress={() => time.set("08:30")}>
          <Text>Reset</Text>
        </Button>
      </View>
    </View>
  );
}

/** Opening hours between 06:00 and 12:00, invalid before 08:00. */
function OpeningHours() {
  const opens = signal("07:30");
  return (
    <View class="w-full max-w-80">
      <Field invalid={opens() < "08:00"}>
        <FieldLabel>
          <Text>Opens at</Text>
        </FieldLabel>
        <TimeField
          value={opens()}
          min="06:00"
          max="12:00"
          hourCycle="h23"
          onChange={({ value }) => opens.set(value)}
          accessibilityLabel="Opens at"
        />
        <FieldDescription>
          <Text>Between 6 and 12 in the morning.</Text>
        </FieldDescription>
        <FieldError>{opens() < "08:00" ? <Text>Not before 8.</Text> : null}</FieldError>
      </Field>
    </View>
  );
}

/** A field at rest, an invalid one and a disabled one. */
function Sample() {
  return (
    <View class="flex-row flex-wrap gap-3">
      <TimeField defaultValue="09:30" hourCycle="h12" accessibilityLabel="Sample" />
      <TimeField defaultValue="21:05" hourCycle="h23" invalid accessibilityLabel="Sample, invalid" />
      <TimeField defaultValue="12:00" hourCycle="h23" disabled accessibilityLabel="Sample, disabled" />
    </View>
  );
}
