// `Dialog`, `Sheet` and `AlertDialog` from TSX, each holding a field: one
// Escape with the focus in the field closes them.
import { mount, Text, View } from "nsh";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  Input,
  Sheet,
  SheetContent,
  SheetHeader,
  SheetTitle,
  Textarea,
} from "nsh-longbridge";

function App() {
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, gap: 8, alignItems: "flex-start" }}>
      <Dialog trigger={<Button><Text>Edit profile</Text></Button>}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>
              <Text>Profile</Text>
            </DialogTitle>
          </DialogHeader>
          <Input accessibilityLabel="Name" />
        </DialogContent>
      </Dialog>
      <Sheet trigger={<Button><Text>Edit notes</Text></Button>}>
        <SheetContent side="right">
          <SheetHeader>
            <SheetTitle>
              <Text>Notes</Text>
            </SheetTitle>
          </SheetHeader>
          <Textarea accessibilityLabel="Note" />
        </SheetContent>
      </Sheet>
      <AlertDialog trigger={<Button><Text>Delete</Text></Button>}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>
              <Text>Delete the project?</Text>
            </AlertDialogTitle>
          </AlertDialogHeader>
          <Input accessibilityLabel="Project name" />
          <AlertDialogFooter>
            <AlertDialogCancel>
              <Text>Cancel</Text>
            </AlertDialogCancel>
            <AlertDialogAction>
              <Text>Delete</Text>
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </View>
  );
}

mount(App);
