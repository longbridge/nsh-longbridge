// `dismissToast` from TSX: from a press, a timer and an effect, each
// closes its toast, whose `toast()` promise then resolves; closing one
// `id` leaves the others. A `dismissToast` right after a `toast()` in the
// same handler closes the toast that call shows: by its `id`, and with
// no `id` along with every other one.
import { effect, mount, signal, Text, View } from "nsh";
import { Button, Toaster, dismissToast, toast } from "nsh-longbridge";

const IDS = ["pressed", "timed", "watched", "again", "other", "last"];

function App() {
  const gone = signal<Record<string, string>>({});
  const closing = signal(false);
  const show = (id: string) =>
    void toast(id, { id, duration: Infinity }).then(({ action }) => gone.set({ ...gone(), [id]: `${action}` }));
  setTimeout(() => {
    show("pressed");
    show("timed");
    show("watched");
    show("other");
    setTimeout(() => dismissToast("timed"), 1000);
  }, 0);
  effect(() => {
    if (closing()) dismissToast("watched");
  });
  return (
    <View style={{ flex: 1 }}>
      {IDS.map((id) => (
        <Text>{`gone:${id}:${gone()[id] ?? "no"}`}</Text>
      ))}
      <Button onPress={() => dismissToast("pressed")}>Dismiss</Button>
      <Button onPress={() => closing.set(true)}>Close</Button>
      <Button
        onPress={() => {
          show("again");
          dismissToast("again");
        }}
      >
        Again
      </Button>
      <Button
        onPress={() => {
          show("last");
          dismissToast();
        }}
      >
        All
      </Button>
      {/* Every toast this app shows mounted (at most six), so each can be read and closed by its `id`. */}
      <Toaster visibleToasts={6} />
    </View>
  );
}

mount(App);
