// `CommandDialog` from TSX, opened by the app's button: its `Command` is
// made a commit after the dialog, and the field still takes the focus.
import { mount, signal, Text, View } from "nsh";
import { Button, Command, CommandDialog, type CommandItem } from "nsh-longbridge";

const items: CommandItem[] = [
  { id: "calendar", label: "Calendar", group: "Suggestions" },
  { id: "profile", label: "Profile", group: "Settings" },
  { id: "billing", label: "Billing", group: "Settings" },
];

function App() {
  const open = signal(false);
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, alignItems: "flex-start" }}>
      <Button variant="outline" onPress={() => open.set(true)}>
        <Text>Open palette</Text>
      </Button>
      <CommandDialog open={open()} onOpenChange={({ open: next }) => open.set(next)}>
        <Command items={items} placeholder="Search commands" />
      </CommandDialog>
    </View>
  );
}

mount(App);
