// The NumberInput page: a quantity, the two layouts, sizes beside an Input
// and a button, states, a price and a percentage with their affixes, and a
// field of a form.

import { signal, Text, View } from "nsh";
import { Button, Field, FieldDescription, FieldLabel, Input, NumberInput, type Size } from "nsh-longbridge";
import { Demo, Demos, Page, Row, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sizes: Size[] = ["xs", "sm", "md", "lg"];

const states: { label: string; note: string; value?: number; invalid?: boolean; readonly?: boolean; disabled?: boolean; min?: number }[] = [
  { label: "Guests", note: "Empty, with a placeholder" },
  { label: "Rooms", note: "At its minimum: − dims", value: 1, min: 1 },
  { label: "Nights", note: "Invalid", value: 40, invalid: true },
  { label: "Seats", note: "Read-only: focusable, selectable", value: 12, readonly: true },
  { label: "Copies", note: "Disabled", value: 3, disabled: true },
];

export function NumberInputPage() {
  return (
    <Page
      eyebrow="Components"
      title="Number Input"
      description="A number typed or stepped with buttons, Up / Down and Page Up / Page Down: a quantity, a price, a size. Steps keep their decimals and stop at min and max."
    >
      <Demo hero>
        <Quantity />
      </Demo>

      <Section
        title="Layouts"
        description="A minus and a plus at the ends, the number centered: a stepper, with two full-size targets for touch screens. With controlsRight, a column of chevrons after the number, which starts where an Input's text does."
      >
        <Demos>
          <Demo label="Default">
            <View class="w-40">
              <NumberInput defaultValue={2} min={0} accessibilityLabel="Tickets" />
            </View>
          </Demo>
          <Demo label="controlsRight">
            <View class="w-48">
              <NumberInput controlsRight defaultValue={250} step={50} min={0} accessibilityLabel="Delay" />
            </View>
          </Demo>
        </Demos>
      </Section>

      <Section
        title="Sizes"
        description="Input's sizes: a NumberInput, an Input and a button of one size line up. The steppers are the field's height less 8; touch screens make them all taller."
      >
        <Demo class="items-stretch">
          {sizes.map((size) => (
            <Row label={size}>
              <View class="w-32">
                <NumberInput size={size} defaultValue={1} min={0} accessibilityLabel={`Quantity, ${size}`} />
              </View>
              <View class="w-36">
                <NumberInput size={size} controlsRight defaultValue={14} accessibilityLabel={`Font size, ${size}`} />
              </View>
              <View class="w-40">
                <Input size={size} placeholder="Note" accessibilityLabel={`Note, ${size}`} />
              </View>
              <Button size={size} variant="outline">
                <Text>Add</Text>
              </Button>
            </Row>
          ))}
        </Demo>
      </Section>

      <Section
        title="States"
        description="No hover on the field; its buttons take the ghost hover. Focus draws a ring around the whole field. A button where a step does nothing dims; read-only dims both; disabled dims the field once."
      >
        <Demo class="items-stretch">
          <View class="w-full flex-row flex-wrap gap-x-8 gap-y-6">
            {states.map((s) => (
              <View class="w-44 gap-2">
                <Text class="text-sm font-medium text-foreground">{s.label}</Text>
                <NumberInput
                  defaultValue={s.value}
                  min={s.min}
                  invalid={s.invalid}
                  readonly={s.readonly}
                  disabled={s.disabled}
                  placeholder="Any"
                  accessibilityLabel={s.label}
                />
                <Text class="text-xs text-muted-foreground">{s.note}</Text>
              </View>
            ))}
          </View>
        </Demo>
      </Section>

      <Section title="Prefix and suffix" description="A currency sign or a unit around the number, muted, inside the buttons. The step sets the decimals shown.">
        <Demos>
          <Demo label="A price">
            <View class="w-48">
              <NumberInput controlsRight defaultValue={9.99} step={0.01} min={0} prefix={<Text>$</Text>} accessibilityLabel="Price" />
            </View>
          </Demo>
          <Demo label="A percentage, the number at its end">
            <View class="w-40">
              <NumberInput defaultValue={50} step={5} min={0} max={100} inputClass="text-right" suffix={<Text>%</Text>} accessibilityLabel="Opacity" />
            </View>
          </Demo>
          <Demo label="A weight">
            <View class="w-48">
              <NumberInput controlsRight defaultValue={2.5} step={0.1} min={0} suffix={<Text>kg</Text>} accessibilityLabel="Weight" />
            </View>
          </Demo>
        </Demos>
      </Section>

      <Section title="In a field" description="A Field hands it its label, its description or error, invalid and disabled; the label focuses it.">
        <Demo>
          <View class="w-full max-w-80">
            <TimeoutField />
          </View>
        </Demo>
      </Section>

      <TokensSection prefix="number-input" component="NumberInput" note="The field itself reads Input's tokens." />
    </Page>
  );
}

/** A controlled quantity from 1 to 10, with what it reports. */
function Quantity() {
  const quantity = signal<number | null>(1);
  return (
    <View class="items-center gap-3">
      <View class="w-36">
        <NumberInput value={quantity()} onChange={({ value }) => quantity.set(value)} min={1} max={10} accessibilityLabel="Quantity" />
      </View>
      <Text class="text-xs text-muted-foreground">{quantity() === null ? "No quantity" : `${quantity()} in the cart, at most 10`}</Text>
    </View>
  );
}

/** A timeout in seconds, invalid above a minute. */
function TimeoutField() {
  const seconds = signal<number | null>(30);
  const invalid = () => (seconds() ?? 0) > 60;
  return (
    <Field invalid={invalid()}>
      <FieldLabel>
        <Text>Timeout</Text>
      </FieldLabel>
      <NumberInput
        controlsRight
        value={seconds()}
        onChange={({ value }) => seconds.set(value)}
        min={0}
        suffix={<Text>s</Text>}
        accessibilityLabel="Timeout"
      />
      <FieldDescription>
        <Text>{invalid() ? "At most 60 seconds." : "How long to wait for a reply."}</Text>
      </FieldDescription>
    </Field>
  );
}
