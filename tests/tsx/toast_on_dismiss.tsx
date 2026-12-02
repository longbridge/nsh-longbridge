// `Toaster`'s `onDismiss` from TSX: the toast and the button that closed
// it, as its exit starts.
import { mount, signal, Text, View } from "nsh";
import { Toaster, toast } from "nsh-longbridge";

function App() {
  const log = signal("");
  setTimeout(
    () => void toast("Archived", { id: "archived", action: { id: "undo", label: "Undo" }, duration: Infinity }),
    0,
  );
  return (
    <View style={{ flex: 1 }}>
      <Text>{`log:${log()}`}</Text>
      <Toaster onDismiss={({ id, action }) => log.set(`${id}:${action}`)} />
    </View>
  );
}

mount(App);
