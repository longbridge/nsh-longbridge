// `Toaster`'s `renderIcon` from TSX: the app's icon for an error toast.
import { mount, Text, View } from "nsh";
import { Toaster, toast } from "nsh-longbridge";

function App() {
  setTimeout(() => void toast("Failed", { kind: "error", duration: Infinity }), 0);
  return (
    <View style={{ flex: 1 }}>
      <Toaster renderIcon={({ kind }) => <Text style={{ fontSize: 4 }}>{`icon:${kind}`}</Text>} />
    </View>
  );
}

mount(App);
