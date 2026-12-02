// `DropdownMenu` from TSX with a disabled submenu whose trigger row has a
// tooltip saying why it is off, and a submenu whose row has a tooltip.
import { mount, Text, View } from "nsh";
import {
  Button,
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuSub,
  DropdownMenuSubTrigger,
  Tooltip,
} from "nsh-longbridge";

function App() {
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, alignItems: "flex-start" }}>
      <DropdownMenu trigger={<Button variant="outline"><Text>Open</Text></Button>}>
        <DropdownMenuItem testID="profile" tooltip={<Tooltip delay={0}><Text>Item tip</Text></Tooltip>}>
          <Text>Profile</Text>
        </DropdownMenuItem>
        <DropdownMenuSub
          disabled
          trigger={
            <DropdownMenuSubTrigger
              testID="sub-export"
              tooltip={<Tooltip delay={0}><Text>Needs a paid plan</Text></Tooltip>}
            >
              <Text>Export</Text>
            </DropdownMenuSubTrigger>
          }
        >
          <DropdownMenuItem>
            <Text>PDF</Text>
          </DropdownMenuItem>
        </DropdownMenuSub>
        <DropdownMenuSub
          trigger={
            <DropdownMenuSubTrigger testID="sub-share">
              <Text>Share</Text>
            </DropdownMenuSubTrigger>
          }
        >
          <DropdownMenuItem testID="share-link" tooltip={<Tooltip delay={0}><Text>Anyone with it</Text></Tooltip>}>
            <Text>Copy link</Text>
          </DropdownMenuItem>
        </DropdownMenuSub>
      </DropdownMenu>
    </View>
  );
}

mount(App);
