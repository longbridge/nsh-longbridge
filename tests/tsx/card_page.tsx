// A page of cards with actions, which the app swaps for another and back,
// as a router does: the cards and their actions go together.
import { mount, signal, Text, View } from "nsh";
import { Button, Card, CardAction, CardDescription, CardHeader, CardTitle } from "nsh-longbridge";

const page = signal("cards");

function Cards() {
  return (
    <View style={{ width: 400, gap: 16 }}>
      {["Revenue", "Customers"].map((title) => (
        <Card>
          <CardHeader>
            <CardTitle>
              <Text>{title}</Text>
            </CardTitle>
            <CardDescription>
              <Text>This month</Text>
            </CardDescription>
            <CardAction>
              <Button size="xs" variant="outline">
                <Text>View</Text>
              </Button>
            </CardAction>
          </CardHeader>
        </Card>
      ))}
    </View>
  );
}

function App() {
  return (
    <View style={{ flex: 1 }}>
      <Button testID="swap" onPress={() => page.set(page() === "cards" ? "other" : "cards")}>
        <Text>Swap</Text>
      </Button>
      {(() => {
        const Current = page() === "cards" ? Cards : () => <Text>Another page</Text>;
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
