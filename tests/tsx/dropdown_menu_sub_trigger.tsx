// `DropdownMenu` from TSX with a submenu whose trigger the app changes
// while the menu is open: a timer swaps the trigger for another, or takes
// it away and gives it back.
import { mount, signal, Text, View } from "nsh";
import { Button, DropdownMenu, DropdownMenuItem, DropdownMenuSub, DropdownMenuSubTrigger } from "nsh-longbridge";

const alt = signal(false);
const shown = signal(true);

function App() {
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, gap: 10, alignItems: "flex-start" }}>
      <Button testID="swap" onPress={() => setTimeout(() => alt.set(!alt()), 500)}>
        <Text>Swap</Text>
      </Button>
      <Button testID="drop" onPress={() => setTimeout(() => shown.set(!shown()), 500)}>
        <Text>Drop</Text>
      </Button>
      <DropdownMenu trigger={<Button variant="outline"><Text>Open</Text></Button>}>
        <DropdownMenuItem>
          <Text>Profile</Text>
        </DropdownMenuItem>
        <DropdownMenuSub
          trigger={
            shown() ? (
              alt() ? (
                <DropdownMenuSubTrigger testID="sub-two"><Text>Two</Text></DropdownMenuSubTrigger>
              ) : (
                <DropdownMenuSubTrigger><Text>One</Text></DropdownMenuSubTrigger>
              )
            ) : undefined
          }
        >
          <DropdownMenuItem>
            <Text>Email</Text>
          </DropdownMenuItem>
        </DropdownMenuSub>
        <DropdownMenuItem>
          <Text>Log out</Text>
        </DropdownMenuItem>
      </DropdownMenu>
    </View>
  );
}

mount(App);
