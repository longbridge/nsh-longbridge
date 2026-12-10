// The gallery's page layout. The page's own words (its head, the sections'
// headings, the scenes' captions) and the frames around the scenes are the
// site's, in its colors and Figtree, as the home page's; what stands inside a
// scene is the library's, on the theme's background, so a preset or a token
// edit recolors the demos and never the page around them.

import { effect, Text, View, type JSX, type ViewRef, windowSize } from "nsh";
import { route } from "../router";
import { pageKind } from "./kinds";
import { narrow, pageScroll } from "./screen";
import { DISPLAY, site } from "./site";
import { Kicker } from "./site-ui";
import { cssColor } from "../theme";

/**
 * A page: a short line (the component's kind on a component's page), its
 * title and one sentence under it, then its sections.
 */
export function Page(props: { title: string; description: string; eyebrow?: string; children?: JSX.Element }) {
  const kicker = () => (props.eyebrow === "Components" ? pageKind(route()) : props.eyebrow);
  const size = () => (narrow() ? 32 : 40);
  return (
    <View style={{ gap: narrow() ? 40 : 56 }}>
      <View class="gap-4">
        <If when={kicker()}>
          <Kicker>{kicker()!}</Kicker>
        </If>
        <View class="gap-3">
          <Text
            style={{
              fontFamily: DISPLAY,
              color: site().ink,
              fontSize: size(),
              lineHeight: Math.round(size() * 1.1),
              fontWeight: "650",
              letterSpacing: -size() * 0.03,
            }}
          >
            {props.title}
          </Text>
          <Text style={{ color: site().muted, fontSize: narrow() ? 15.5 : 16.5, lineHeight: narrow() ? 24 : 27, maxWidth: 600 }}>
            {props.description}
          </Text>
        </View>
      </View>
      {props.children}
    </View>
  );
}

/** A section: a heading, a sentence, and what it shows. */
export function Section(props: { title: string; description?: string; children?: JSX.Element; class?: string }) {
  return (
    <View class={`gap-6 ${props.class ?? ""}`}>
      <View class="gap-2">
        <Text
          style={{ fontFamily: DISPLAY, color: site().ink, fontSize: 22, lineHeight: 28, fontWeight: "600", letterSpacing: -0.5 }}
        >
          {props.title}
        </Text>
        <If when={props.description}>
          <Text style={{ color: site().muted, fontSize: 14.5, lineHeight: 23, maxWidth: 620 }}>{props.description!}</Text>
        </If>
      </View>
      {props.children}
    </View>
  );
}

/** The header's height (`h-14`). */
const HEADER = 56;

/** The scenes' frame: its corner, and a soft neutral shadow under its edge. */
const RADIUS = 14;
const SHADOW = "0 1px 2px #0000000a, 0 4px 16px -8px #00000014";

/**
 * The grid a scene may ask for (`texture="grid"`): a faint one in the theme's foreground over its background, a step
 * of 24. Only for a lone floating element (a tooltip, a popover, one control): anything with rows or edges of its own
 * stays on the plain ground, where the grid's lines would fight its own.
 */
const grid = () => {
  const line = `${cssColor("foreground").slice(0, 7)}09`;
  return [
    `repeating-linear-gradient(90deg, ${line} 0px, ${line} 1px, transparent 1px, transparent 24px)`,
    `repeating-linear-gradient(0deg, ${line} 0px, ${line} 1px, transparent 1px, transparent 24px)`,
  ].join(", ");
};

/**
 * A scene: the components on the theme's background (or the class a page gives it), in the site's frame (a
 * hairline, a soft shadow), with its caption (`label`) in the frame's foot. The ground is plain unless the scene
 * asks for the grid (`texture`).
 * `hero` is the large one at the top of a component page.
 */
export function Demo(props: {
  children?: JSX.Element;
  class?: string;
  hero?: boolean;
  label?: string;
  row?: boolean;
  /** The scene's ground: plain (the default), or the faint grid, for a lone floating element only. */
  texture?: "grid";
  /**
   * Told whether the scene's top is in the window (below the header), as the page scrolls: a scene holding a layer
   * open shows it only then, so the layer never stays at the window's edge or over the header.
   */
  inView?: (shown: boolean) => void;
}) {
  let scene: ViewRef | undefined;
  if (props.inView) {
    const report = props.inView;
    effect(() => {
      pageScroll();
      const height = windowSize().height;
      scene?.measure().then((m) => {
        if (m) report(m.pagePosition.y > HEADER - 16 && m.pagePosition.y < height - 64);
      });
    });
  }
  const s = () => site();
  // Inside the edge: the fills turn with the frame's corners.
  const inner = RADIUS - 1;
  return (
    <View
      class="flex-1 min-w-[240px]"
      style={{ borderRadius: RADIUS, borderWidth: 1, borderColor: s().border, boxShadow: SHADOW, backgroundColor: s().band }}
      ref={(r: ViewRef) => (scene = r)}
    >
      <View
        class={`flex-1 items-center justify-center bg-background ${
          props.hero ? `min-h-[216px] ${narrow() ? "p-5" : "px-10 py-12"}` : `min-h-[148px] ${narrow() ? "p-4" : "p-7"}`
        } ${props.row ? "flex-row flex-wrap content-center gap-3" : "gap-4"} ${props.class ?? ""}`}
        style={{
          backgroundImage: props.texture === "grid" ? grid() : undefined,
          borderTopLeftRadius: inner,
          borderTopRightRadius: inner,
          borderBottomLeftRadius: props.label ? 0 : inner,
          borderBottomRightRadius: props.label ? 0 : inner,
        }}
      >
        {props.children}
      </View>
      <If when={props.label}>
        <View
          class="justify-center"
          style={{
            minHeight: 40,
            paddingHorizontal: 14,
            paddingVertical: 10,
            borderTopWidth: 1,
            borderColor: s().line,
            borderBottomLeftRadius: inner,
            borderBottomRightRadius: inner,
          }}
        >
          <Text style={{ color: s().muted, fontSize: 12.5, lineHeight: 18 }}>{props.label!}</Text>
        </View>
      </If>
    </View>
  );
}

/** Scenes side by side, wrapping to a column when narrow. */
export function Demos(props: { children?: JSX.Element }) {
  return <View class="flex-row flex-wrap gap-5">{props.children}</View>;
}

/** A small muted caption. */
export function Caption(props: { children: string; class?: string }) {
  return <Text class={`text-xs text-muted-foreground ${props.class ?? ""}`}>{props.children}</Text>;
}

/** A row of a scene: a muted name at the start (above, at phone widths), the components after it. */
export function Row(props: { label: string; children?: JSX.Element; class?: string }) {
  return (
    <View class={`${narrow() ? "gap-2" : "flex-row items-center gap-4"} ${props.class ?? ""}`}>
      <Text class={`${narrow() ? "" : "w-20"} text-xs text-muted-foreground`}>{props.label}</Text>
      <View class="flex-1 flex-row flex-wrap items-center gap-3">{props.children}</View>
    </View>
  );
}
