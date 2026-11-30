// `Button` from TSX with a string child and an element child: the string
// is its label, the element (an icon) sits beside it.
import { mount, View } from "nsh";
import { Button, Icon } from "nsh-longbridge";

function App() {
  return (
    <View style={{ paddingTop: 40, paddingLeft: 40, alignItems: "flex-start" }}>
      <Button variant="outline">
        <Icon testID="glyph" name="plus" />
        Save
      </Button>
    </View>
  );
}

mount(App);
