// `ContextMenu` from TSX: the secondary button on its trigger opens it,
// and an item chosen reports and closes it.
import { mount, signal, Text, View } from "nsh";
import { ContextMenu, DropdownMenuItem } from "nsh-longbridge";

function App() {
  const chose = signal("");
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, alignItems: "flex-start" }}>
      <ContextMenu
        trigger={
          <View testID="file" style={{ width: 200, height: 40 }}>
            <Text>Roadmap</Text>
          </View>
        }
      >
        <DropdownMenuItem onSelect={() => chose.set("rename")}>
          <Text>Rename</Text>
        </DropdownMenuItem>
        <DropdownMenuItem variant="destructive">
          <Text>Delete</Text>
        </DropdownMenuItem>
      </ContextMenu>
      <Text>{`chose:${chose()}`}</Text>
    </View>
  );
}

mount(App);
