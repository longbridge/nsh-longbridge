// `TimeField` from TSX: an app's `accessibilityDescribedBy` beside the
// description of a `Field` around it.
import { mount, signal, Text, View, type ViewRef } from "nsh";
import { Field, FieldDescription, FieldLabel, TimeField } from "nsh-longbridge";

function App() {
  const hint = signal<ViewRef | null>(null);
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, gap: 12, alignItems: "flex-start" }}>
      <Text ref={(r: ViewRef) => hint.set(r)}>Any time today.</Text>
      <TimeField accessibilityLabel="Alone" accessibilityDescribedBy={hint()} />
      <Field>
        <FieldLabel>
          <Text>In a field</Text>
        </FieldLabel>
        <TimeField accessibilityLabel="In a field" accessibilityDescribedBy={hint()} />
        <FieldDescription>
          <Text>In the morning.</Text>
        </FieldDescription>
      </Field>
    </View>
  );
}

mount(App);
