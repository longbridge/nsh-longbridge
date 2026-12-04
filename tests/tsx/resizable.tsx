// `ResizablePanelGroup` from TSX: panels made where `nsh/base`'s group
// places them (its lazy children), a nested vertical group, and the sizes
// a drag reports, kept by the app as the sidebar's `preferredSize`.
import { mount, signal, Text, View } from "nsh";
import { ResizablePanel, ResizablePanelGroup } from "nsh-longbridge";

function App() {
  const sidebar = signal(150);
  const reported = signal("none");
  return (
    <View style={{ width: 400 }}>
      <View style={{ height: 200 }}>
        <ResizablePanelGroup
          handleThumb
          handleAccessibilityLabel="Width"
          onResize={({ sizes }) => reported.set(sizes.map((s) => Math.round(s)).join(", "))}
        >
          <ResizablePanel preferredSize={sidebar()} minSize={100} maxSize={200} onResize={({ size }) => sidebar.set(size)}>
            <Text>Sidebar</Text>
          </ResizablePanel>
          <ResizablePanel>
            <ResizablePanelGroup axis="vertical" handleAccessibilityLabel="Height">
              <ResizablePanel>
                <Text>Editor</Text>
              </ResizablePanel>
              <ResizablePanel preferredSize={80} minSize={40}>
                <Text>Output</Text>
              </ResizablePanel>
            </ResizablePanelGroup>
          </ResizablePanel>
        </ResizablePanelGroup>
      </View>
      <Text>{`Reported ${reported()}`}</Text>
      <Text>{`Sidebar ${Math.round(sidebar())}`}</Text>
    </View>
  );
}

mount(App);
