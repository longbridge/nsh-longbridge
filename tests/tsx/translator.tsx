// `setTranslator` from TSX: while the app's component runs, from an
// effect and from a press. The loading button's name follows each one.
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
    </View>
  );
}

mount(App);
