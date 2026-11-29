// `Dialog` from TSX with a library `Button` as its trigger: the press
// opens it, its panel growing out of the point pressed, and its
// `DialogClose` closes it (it is not the trigger).
import { mount, Text, View } from "nsh";
import {
  Button,
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "nsh-longbridge";

function App() {
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, alignItems: "flex-start" }}>
      <Dialog trigger={<Button variant="outline"><Text>Edit profile</Text></Button>}>
        <DialogContent>
          <DialogHeader testID="header">
            <DialogTitle>
              <Text>Profile</Text>
            </DialogTitle>
            <DialogDescription>
              <Text>Make changes to your profile here.</Text>
            </DialogDescription>
          </DialogHeader>
          <DialogClose>
            <Text>Cancel</Text>
          </DialogClose>
        </DialogContent>
      </Dialog>
    </View>
  );
}

mount(App);
