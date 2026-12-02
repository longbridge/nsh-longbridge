// `Alert` from TSX: an icon by name, the destructive variant, a role, and
// a `Button` in its action.
import { mount, Text, View } from "nsh";
import { Alert, AlertAction, AlertDescription, AlertTitle, Button } from "nsh-longbridge";

function App() {
  return (
    <View style={{ width: 400 }}>
      <Alert testID="tsx" variant="destructive" icon="octagon-x" role="summary">
        <AlertTitle>
          <Text>Payment failed</Text>
        </AlertTitle>
        <AlertDescription>
          <Text>Your card was declined.</Text>
        </AlertDescription>
        <AlertAction>
          <Button testID="update" size="xs" variant="outline">
            <Text>Update</Text>
          </Button>
        </AlertAction>
      </Alert>
    </View>
  );
}

mount(App);
