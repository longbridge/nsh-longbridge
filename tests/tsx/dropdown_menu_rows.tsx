// `DropdownMenu` from TSX with rows of free content: an icon or an app's
// element before the label, a badge or a shortcut at the end, and radio
// items with a description under the label.
import { mount, Text, View } from "nsh";
import {
  Badge,
  Button,
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuShortcut,
  Icon,
} from "nsh-longbridge";

function App() {
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, alignItems: "flex-start" }}>
      <DropdownMenu defaultOpen trigger={<Button variant="outline"><Text>Open</Text></Button>}>
        <DropdownMenuItem testID="copy-row">
          <Icon testID="copy-icon" name="copy" />
          <Text>Copy</Text>
          <DropdownMenuShortcut><Text>⌘C</Text></DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuItem testID="model-row">
          <View testID="logo" style={{ width: 20, height: 20 }} />
          <Text>Model</Text>
          <Badge testID="badge"><Text>New</Text></Badge>
        </DropdownMenuItem>
        <DropdownMenuRadioGroup value="fast">
          <DropdownMenuRadioItem testID="fast-row" value="fast" description="For everyday tasks">
            <Text>Fast</Text>
          </DropdownMenuRadioItem>
          <DropdownMenuRadioItem testID="deep-row" value="deep" description="Takes longer, thinks more">
            <Text>Deep</Text>
          </DropdownMenuRadioItem>
        </DropdownMenuRadioGroup>
      </DropdownMenu>
    </View>
  );
}

mount(App);
