// `HoverCard` from TSX: a library `Button` as its trigger (which takes the
// press itself, before the trigger slot's view) opens it on a touch screen
// and follows the pointer on a desktop; a button in it is not its trigger.
import { mount, signal, Text, View } from "nsh";
import { Button, HoverCard } from "nsh-longbridge";

function App() {
  const pressed = signal(0);
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, gap: 20, alignItems: "flex-start" }}>
      <HoverCard trigger={<Button variant="link" onPress={() => pressed.set(pressed() + 1)}><Text>@ada</Text></Button>}>
        <Text>Ada Lovelace</Text>
        <Button testID="follow"><Text>Follow</Text></Button>
      </HoverCard>
      <HoverCard placement="right" trigger={<View testID="plain" style={{ width: 40, height: 20 }} />}>
        <Text>From a view</Text>
      </HoverCard>
      <View testID="away" style={{ width: 40, height: 40 }} />
      <Text>{`pressed:${pressed()}`}</Text>
    </View>
  );
}

mount(App);
