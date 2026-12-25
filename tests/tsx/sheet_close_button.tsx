// `SheetContent`'s "×" from TSX: left out, taken away with `closeButton`, and
// with the deprecated `showCloseButton`.
import { mount, Text, View } from "nsh";
import { Button, Sheet, SheetContent, SheetTitle } from "nsh-ui";

function App() {
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, gap: 12, alignItems: "flex-start" }}>
      <Sheet trigger={<Button><Text>Left out</Text></Button>}>
        <SheetContent>
          <SheetTitle>
            <Text>Profile</Text>
          </SheetTitle>
        </SheetContent>
      </Sheet>
      <Sheet trigger={<Button><Text>New name</Text></Button>}>
        <SheetContent closeButton={false}>
          <SheetTitle>
            <Text>Profile</Text>
          </SheetTitle>
        </SheetContent>
      </Sheet>
      <Sheet trigger={<Button><Text>Old name</Text></Button>}>
        <SheetContent showCloseButton={false}>
          <SheetTitle>
            <Text>Profile</Text>
          </SheetTitle>
        </SheetContent>
      </Sheet>
    </View>
  );
}

mount(App);
