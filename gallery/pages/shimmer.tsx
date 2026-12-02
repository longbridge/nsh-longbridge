// The Shimmer page: an assistant thinking, status lines, type sizes, a
// wrapped line, and a scope that stills it.

import { effect, signal, Text, untracked, View } from "nsh";
import { Button, Card, CardContent, Shimmer, Spinner, ThemeScope } from "nsh-longbridge";
import { Demo, Demos, Page, Section } from "../ui/layout";
import { TokensSection } from "../ui/tokens";

const sizes = ["text-xs", "text-sm", "text-base", "text-lg"];
const steps = ["Thinking…", "Searching 4 sources…", "Writing the answer…"];

export function ShimmerPage() {
  return (
    <Page
      eyebrow="Components"
      title="Shimmer"
      description="Text that shimmers while the app waits for what it names: a highlight sweeps across muted words, again and again. Still with reduced motion; it pulses on Windows."
    >
      <Demo hero>
        <AssistantDemo />
      </Demo>

      <Section title="Type" description="Its text styles come from around it and from its class; the highlight's width and speed stay the same.">
        <Demos>
          <Demo class="items-start gap-3" label="text-xs, text-sm, text-base, text-lg">
            {sizes.map((s) => (
              <Shimmer class={s}>Generating…</Shimmer>
            ))}
          </Demo>
          <Demo class="items-start gap-3" label="Medium weight, and a long line that wraps">
            <Shimmer class="text-sm font-medium">Thinking…</Shimmer>
            <View class="w-[220px]">
              <Shimmer class="text-sm">Reading the quarterly report and the notes from last week’s review…</Shimmer>
            </View>
          </Demo>
        </Demos>
      </Section>

      <Section title="In place" description="Beside a spinner on a status line, and in a card. A ThemeScope with shimmer-animate 0 stills it, as with reduced motion.">
        <Demos>
          <Demo class="items-start gap-3" label="A status line, and one in a scope that stills it">
            <View class="flex-row items-center gap-2">
              <Spinner size="sm" class="text-muted-foreground" />
              <Shimmer class="text-sm">Syncing 3 of 12 files…</Shimmer>
            </View>
            <ThemeScope tokens={{ "shimmer-animate": 0 }}>
              <Shimmer class="text-sm">Syncing 3 of 12 files…</Shimmer>
            </ThemeScope>
          </Demo>
          <Demo label="In a card">
            <Card class="w-full max-w-[320px]">
              <CardContent>
                <Shimmer class="text-sm">Preparing your report…</Shimmer>
              </CardContent>
            </Card>
          </Demo>
        </Demos>
      </Section>

      <TokensSection prefix="shimmer" component="Shimmer" note="Its type is the text's around it or its class's: no token of its own." />
    </Page>
  );
}

/** An assistant that thinks, searches and writes, then answers; again on Ask again. */
function AssistantDemo() {
  const step = signal(0);
  const round = signal(0);
  // Each round's timers go with it: Ask again starts over, and leaving the
  // page stops them.
  effect(() => {
    round();
    untracked(() => step.set(0));
    const timers = [1, 2, 3].map((n) => setTimeout(() => step.set(n), n * 2400));
    return () => timers.forEach(clearTimeout);
  });
  const run = () => round.set(round() + 1);
  return (
    <View class="w-full max-w-[440px] gap-4">
      <View class="self-end rounded-lg bg-secondary px-3 py-2">
        <Text class="text-sm text-secondary-foreground">How did revenue change last quarter?</Text>
      </View>
      <Card class="w-full">
        <CardContent class="gap-3">
          {step() < 3 ? (
            <Shimmer class="text-sm">{steps[step()]}</Shimmer>
          ) : (
            <Text class="text-sm text-card-foreground">Revenue grew 12% over the quarter before, led by the new subscription plans.</Text>
          )}
        </CardContent>
      </Card>
      <View class="flex-row justify-end">
        <Button size="sm" variant="outline" onPress={run}>
          <Text>Ask again</Text>
        </Button>
      </View>
    </View>
  );
}
