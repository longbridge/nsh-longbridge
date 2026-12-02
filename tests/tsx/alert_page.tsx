// A page with alerts that the app swaps for another and back, as a
// router does: the alerts and their parts go together.
import { mount, signal, Text, View } from "nsh";
import { Alert, AlertAction, AlertDescription, AlertTitle, Button } from "nsh-longbridge";

const page = signal("alerts");

function Alerts() {
  return (
    <View style={{ width: 400 }}>
      <Alert icon="circle-check" role="none">
        <AlertTitle>
          <Text>Saved</Text>
        </AlertTitle>
        <AlertDescription>
          <Text>Your changes apply to everyone.</Text>
        </AlertDescription>
      </Alert>
      <Alert variant="destructive" icon="octagon-x" role="none">
        <AlertTitle>
          <Text>Payment failed</Text>
        </AlertTitle>
        <AlertDescription>
          <Text>Your card was declined.</Text>
        </AlertDescription>
        <AlertAction>
          <Button size="xs" variant="outline">
            <Text>Update</Text>
          </Button>
        </AlertAction>
      </Alert>
    </View>
  );
}

function App() {
  return (
    <View style={{ flex: 1 }}>
      <Button testID="swap" onPress={() => page.set(page() === "alerts" ? "other" : "alerts")}>
        <Text>Swap</Text>
      </Button>
      {(() => {
        const Current = page() === "alerts" ? Alerts : () => <Text>Another page</Text>;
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
