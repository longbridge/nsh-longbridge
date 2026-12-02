// `DropdownMenu` from TSX: its `onCloseAutoFocus` gives the focus to
// another view as it closes, instead of the trigger.
import { mount, signal, Text, View, type ViewRef } from "nsh";
import { Button, DropdownMenu, DropdownMenuItem } from "nsh-longbridge";

function App() {
  const log = signal("log");
  const note = (what: string) => log.set(`${log()} ${what}`);
  let notes: ViewRef | undefined;
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, alignItems: "flex-start" }}>
      <Text>{log()}</Text>
      <DropdownMenu
        trigger={
          <Button variant="outline">
            <Text>Account</Text>
          </Button>
        }
        onCloseAutoFocus={() => {
          note("auto");
          notes?.focus();
        }}
      >
        <DropdownMenuItem>
          <Text>Profile</Text>
        </DropdownMenuItem>
      </DropdownMenu>
      <View
        ref={(node) => (notes = node)}
        focusable
        onFocus={() => note("notes")}
        style={{ width: 100, height: 40 }}
      />
    </View>
  );
}

mount(App);
