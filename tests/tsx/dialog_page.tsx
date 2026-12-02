// A page whose open dialog (a title, a description) and open alert (a
// media tile, a title, its answers) take the page away, as a press in a
// dialog that goes to another page does: each goes with the page, open.
import { mount, signal, Text, View } from "nsh";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogMedia,
  AlertDialogTitle,
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  Icon,
} from "nsh-longbridge";

const page = signal("dialogs");
const leave = () => page.set("other");

function Dialogs() {
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, gap: 16, alignItems: "flex-start" }}>
      <Dialog trigger={<Button variant="outline"><Text>Edit profile</Text></Button>}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>
              <Text>Profile</Text>
            </DialogTitle>
            <DialogDescription>
              <Text>Make changes to your profile here.</Text>
            </DialogDescription>
          </DialogHeader>
          <Button testID="leave-dialog" onPress={leave}>
            <Text>Leave</Text>
          </Button>
        </DialogContent>
      </Dialog>
      <AlertDialog trigger={<Button variant="destructive"><Text>Delete</Text></Button>}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogMedia>
              <Icon name="trash-2" />
            </AlertDialogMedia>
            <AlertDialogTitle>
              <Text>Delete 3 files?</Text>
            </AlertDialogTitle>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>
              <Text>Cancel</Text>
            </AlertDialogCancel>
            <Button testID="leave-alert" onPress={leave}>
              <Text>Leave</Text>
            </Button>
            <AlertDialogAction>
              <Text>Remove</Text>
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </View>
  );
}

function App() {
  return (
    <View style={{ flex: 1 }}>
      <Button testID="back" onPress={() => page.set("dialogs")}>
        <Text>Back</Text>
      </Button>
      {(() => {
        const Current = page() === "dialogs" ? Dialogs : () => <Text>Another page</Text>;
        return (
          <View>
            <Current />
          </View>
        );
      })()}
    </View>
  );
}

mount(App);
