// A separator whose children come and go: a slash while `slash` is on,
// the chevron otherwise.
import { mount, signal, Text, View } from "nsh";
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator, Button } from "nsh-longbridge";

const slash = signal(false);

function App() {
  return (
    <View style={{ flex: 1, gap: 16 }}>
      <Button testID="toggle" onPress={() => slash.set(!slash())}>
        <Text>Toggle</Text>
      </Button>
      <Breadcrumb>
        <BreadcrumbList>
          <BreadcrumbItem>
            <BreadcrumbLink href="/">
              <Text>Home</Text>
            </BreadcrumbLink>
          </BreadcrumbItem>
          <BreadcrumbSeparator testID="separator">{slash() ? <Text>/</Text> : null}</BreadcrumbSeparator>
          <BreadcrumbItem>
            <BreadcrumbPage>
              <Text>Docs</Text>
            </BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>
    </View>
  );
}

mount(App);
