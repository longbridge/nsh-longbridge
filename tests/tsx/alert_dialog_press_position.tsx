// `AlertDialog` from TSX, opened by the app from a button outside it: the
// press's `pagePosition` (none from the keyboard) is its `pressPosition`,
// which its panel grows out of.
import { mount, type Point, signal, Text, View } from "nsh";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
} from "nsh-longbridge";

function App() {
  const open = signal(false);
  const pressedAt = signal<Point | null>(null);
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, alignItems: "flex-start" }}>
      <Button
        variant="destructive"
        onPress={(e) => {
          pressedAt.set(e.pointerType ? e.pagePosition : null);
          open.set(true);
        }}
      >
        <Text>Delete</Text>
      </Button>
      <AlertDialog
        open={open()}
        pressPosition={pressedAt()}
        onOpenChange={({ open: next }) => open.set(next)}
      >
        <AlertDialogContent>
          <AlertDialogHeader testID="header">
            <AlertDialogTitle>
              <Text>Delete 3 files?</Text>
            </AlertDialogTitle>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>
              <Text>Cancel</Text>
            </AlertDialogCancel>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </View>
  );
}

mount(App);
