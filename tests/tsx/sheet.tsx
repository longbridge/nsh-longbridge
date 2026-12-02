// `Sheet` from TSX with a library `Button` as its trigger: the press opens
// it, and its `SheetClose` closes it (it is not the trigger).
import { mount, Text, View } from "nsh";
import {
  Button,
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
} from "nsh-longbridge";

function App() {
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, alignItems: "flex-start" }}>
      <Sheet trigger={<Button variant="outline"><Text>Edit profile</Text></Button>}>
        <SheetContent placement="left">
          <SheetHeader testID="header">
            <SheetTitle>
              <Text>Profile</Text>
            </SheetTitle>
            <SheetDescription>
              <Text>Make changes to your profile here.</Text>
            </SheetDescription>
          </SheetHeader>
          <SheetFooter>
            <SheetClose>
              <Text>Cancel</Text>
            </SheetClose>
          </SheetFooter>
        </SheetContent>
      </Sheet>
    </View>
  );
}

mount(App);
