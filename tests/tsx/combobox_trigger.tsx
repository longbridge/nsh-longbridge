// `Combobox`'s chevron button from TSX: left out, taken away with
// `triggerVisible`, and with the deprecated `showTrigger`.
import { mount, View } from "nsh";
import { Combobox, type SelectItem } from "nsh-ui";

const frameworks: SelectItem[] = [
  { value: "next", title: "Next.js" },
  { value: "astro", title: "Astro" },
];

function App() {
  return (
    <View style={{ padding: 20, gap: 12, width: 320 }}>
      <Combobox items={frameworks} accessibilityLabel="Left out" />
      <Combobox items={frameworks} triggerVisible={false} accessibilityLabel="New name" />
      <Combobox items={frameworks} showTrigger={false} accessibilityLabel="Old name" />
    </View>
  );
}

mount(App);
