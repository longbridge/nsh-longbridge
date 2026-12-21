// `Combobox`'s ref from TSX: a `Label` before it names it through a
// signal, and a press calls its `focus()`.
import { mount, signal, Text, View } from "nsh";
import { Combobox, type ComboboxRef, Label, type SelectItem } from "nsh-longbridge";

const frameworks: SelectItem[] = [
  { value: "next", title: "Next.js" },
  { value: "astro", title: "Astro" },
];

function App() {
  const stack = signal<ComboboxRef>();
  return (
    <View style={{ padding: 20, gap: 12, width: 320 }}>
      <Label htmlFor={stack()}>
        <Text>Your stack</Text>
      </Label>
      <Combobox ref={stack} items={frameworks} accessibilityLabel="Stack" />
      <View onPress={() => stack()?.focus()}>
        <Text>Focus stack</Text>
      </View>
    </View>
  );
}

mount(App);
