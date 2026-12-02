// `Shimmer` from TSX: its `children` is a string, the first such prop of
// the library. A literal child and a signal's value both reach the words
// and their highlight's copy; a press changes the signal.
import { mount, signal, View } from "nsh";
import { Shimmer } from "nsh-longbridge";

function App() {
  const status = signal("Thinking…");
  return (
    <View style={{ padding: 10, gap: 8, alignItems: "flex-start" }}>
      <Shimmer testID="literal">Generating…</Shimmer>
      <Shimmer testID="signal">{status()}</Shimmer>
      <View testID="next" style={{ width: 40, height: 40 }} onPress={() => status.set("Searching 4 sources…")} />
    </View>
  );
}

mount(App);
