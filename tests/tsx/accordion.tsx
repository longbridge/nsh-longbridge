// An accordion written in TSX: string titles and content, the app's value
// shown as `open:…`.
import { mount, signal, Text, View } from "nsh";
import { Accordion, AccordionItem, AccordionPanel, AccordionTrigger } from "nsh-longbridge";

const open = signal<string[]>([]);

function App() {
  return (
    <View style={{ width: 400 }}>
      <Accordion value={open()} onChange={({ value }) => open.set(value)}>
        <AccordionItem value="a11y">
          <AccordionTrigger>Is it accessible?</AccordionTrigger>
          <AccordionPanel>Yes. It has the heading and button roles.</AccordionPanel>
        </AccordionItem>
        <AccordionItem value="style">
          <AccordionTrigger testID="styled" accessibilityLabel="Styling">Is it styled?</AccordionTrigger>
          <AccordionPanel>Yes. It takes the library's look.</AccordionPanel>
        </AccordionItem>
      </Accordion>
      <Text>{`open:${open().join(",")}`}</Text>
    </View>
  );
}

mount(App);
