// A page with a table whose rows hold overlays (a popover, a menu, a
// select) and controls, which the app swaps for another and back, as a
// router does: the rows and what is in them go together.
import { mount, signal, Text, View } from "nsh";
import {
  Button,
  Checkbox,
  DropdownMenu,
  DropdownMenuItem,
  Popover,
  Select,
  Table,
  TableBody,
  TableCell,
  TableRow,
} from "nsh-longbridge";

const page = signal("table");
const formats = [
  { value: "pdf", title: "PDF" },
  { value: "csv", title: "CSV" },
];

function Rows() {
  return (
    <View style={{ width: 600 }}>
      <Table accessibilityLabel="Invoices">
        <TableBody>
          {["INV001", "INV002", "INV003"].map((id) => (
            <TableRow>
              <TableCell class="w-[48px] flex-none">
                <Checkbox accessibilityLabel={`Select ${id}`} />
              </TableCell>
              <TableCell>
                <Text>{id}</Text>
              </TableCell>
              <TableCell>
                <Popover trigger={<Button variant="ghost"><Text>{`Note ${id}`}</Text></Button>}>
                  <Text>A note</Text>
                </Popover>
              </TableCell>
              <TableCell>
                <DropdownMenu trigger={<Button variant="ghost"><Text>{`Actions ${id}`}</Text></Button>}>
                  <DropdownMenuItem>
                    <Text>Copy</Text>
                  </DropdownMenuItem>
                </DropdownMenu>
              </TableCell>
              <TableCell>
                <Select items={formats} defaultValue="pdf" accessibilityLabel={`Format of ${id}`} />
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </View>
  );
}

function App() {
  return (
    <View style={{ flex: 1 }}>
      <Button testID="swap" onPress={() => page.set(page() === "table" ? "other" : "table")}>
        <Text>Swap</Text>
      </Button>
      {(() => {
        const Current = page() === "table" ? Rows : () => <Text>Another page</Text>;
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
