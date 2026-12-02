// `dismissToast` from TSX: from a press, a timer and an effect, each
// closes its toast, whose `toast()` promise then resolves.
import { effect, mount, signal, Text, View } from "nsh";
import { Button, Toaster, dismissToast, toast } from "nsh-longbridge";

function App() {
  const gone = signal<Record<string, string>>({});
  const closing = signal(false);
  const show = (id: string) =>
    void toast(id, { id, duration: Infinity }).then(({ action }) => gone.set({ ...gone(), [id]: `${action}` }));
  setTimeout(() => {
    show("pressed");
    show("timed");
    show("watched");
    setTimeout(() => dismissToast("timed"), 1000);
  }, 0);
  effect(() => {
    if (closing()) dismissToast("watched");
  });
  return (
    <View style={{ flex: 1 }}>
      <Text>{`gone:pressed:${gone().pressed ?? "no"}`}</Text>
      <Text>{`gone:timed:${gone().timed ?? "no"}`}</Text>
      <Text>{`gone:watched:${gone().watched ?? "no"}`}</Text>
      <Button onPress={() => dismissToast("pressed")}>Dismiss</Button>
      <Button onPress={() => closing.set(true)}>Close</Button>
      <Toaster />
    </View>
  );
}

mount(App);
