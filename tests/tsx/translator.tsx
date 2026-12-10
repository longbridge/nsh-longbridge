// `setTranslator` from TSX: while the app's component runs, from an
// effect and from a press. The loading button's name follows each one.
// "Twice" calls it twice in one press: the last call (back to English)
// wins over the first, whose answers come a JS turn later.
import { effect, mount, signal, View } from "nsh";
import { Button, setTranslator } from "nsh-longbridge";

function App() {
  const german = signal(false);
  setTranslator((key) => (key === "loading" ? "Chargement" : null));
  effect(() => {
    if (german()) setTranslator((key) => (key === "loading" ? "Laden" : null));
  });
  return (
    <View style={{ flex: 1 }}>
      <Button iconOnly icon="plus" loading />
      <Button onPress={() => setTranslator(null)}>English</Button>
      <Button onPress={() => german.set(true)}>German</Button>
      <Button
        onPress={() => {
          setTranslator((key) => (key === "loading" ? "Eins" : null));
          setTranslator(null);
        }}
      >
        Twice
      </Button>
    </View>
  );
}

mount(App);
