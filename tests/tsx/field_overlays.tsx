// `Field` and `FieldSet` from TSX with overlays opened inside them: a
// dialog opened from a disabled set, and a popover in an invalid field
// with a description, whose inputs are not part of the set or the field.
import { mount, Text, View } from "nsh";
import {
  Button,
  Dialog,
  DialogContent,
  DialogTitle,
  Field,
  FieldDescription,
  FieldLabel,
  FieldSet,
  Input,
  Popover,
} from "nsh-longbridge";

function App() {
  return (
    <View style={{ padding: 20, width: 400, gap: 20, alignItems: "flex-start" }}>
      <FieldSet disabled accessibilityLabel="Locked set">
        <Field>
          <FieldLabel>
            <Text>Card</Text>
          </FieldLabel>
          <Input accessibilityLabel="Card box" />
        </Field>
        <Dialog trigger={<Button><Text>Edit</Text></Button>}>
          <DialogContent>
            <DialogTitle>
              <Text>Change the card</Text>
            </DialogTitle>
            <Input accessibilityLabel="Dialog box" />
          </DialogContent>
        </Dialog>
      </FieldSet>
      <Field invalid>
        <FieldLabel>
          <Text>Amount</Text>
        </FieldLabel>
        <Popover trigger={<Button><Text>Pick</Text></Button>}>
          <Input accessibilityLabel="Popover box" />
        </Popover>
        <FieldDescription>
          <Text>In dollars.</Text>
        </FieldDescription>
      </Field>
    </View>
  );
}

mount(App);
