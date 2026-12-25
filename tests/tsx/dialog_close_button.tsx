// `DialogContent`'s "×" from TSX: left out, taken away with `closeButton`, and
// with the deprecated `showCloseButton`.
import { mount, Text, View } from "nsh";
import { Button, Dialog, DialogContent, DialogTitle } from "nsh-ui";

function App() {
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, gap: 12, alignItems: "flex-start" }}>
      <Dialog trigger={<Button><Text>Left out</Text></Button>}>
        <DialogContent>
          <DialogTitle>
            <Text>Profile</Text>
          </DialogTitle>
        </DialogContent>
      </Dialog>
      <Dialog trigger={<Button><Text>New name</Text></Button>}>
        <DialogContent closeButton={false}>
          <DialogTitle>
            <Text>Profile</Text>
          </DialogTitle>
        </DialogContent>
      </Dialog>
      <Dialog trigger={<Button><Text>Old name</Text></Button>}>
        <DialogContent showCloseButton={false}>
          <DialogTitle>
            <Text>Profile</Text>
          </DialogTitle>
        </DialogContent>
      </Dialog>
    </View>
  );
}

mount(App);
