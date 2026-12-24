// The site's own colors (its surfaces, text, accent and code), as plain data
// (no NSH), so the website writes the same ones as CSS (`site.ts` explains
// what they are for; `website/src/lib/site-css.ts`).

/** nsh.dev's surfaces, text and accent, per appearance. */
export const sites = {
  light: {
    /** The page. */
    ground: "#ffffff",
    /** The hero's ground, top to bottom: a cool gray-white. */
    heroTop: "#f4f6f5",
    heroBottom: "#fbfcfb",
    card: "#ffffff",
    /** Recessed surfaces: tracks, code, the demo stage. */
    inset: "#f1f4f2",
    /** Raised controls and tinted bands. */
    raised: "#f7f9f8",
    /** Side panels. */
    sidebar: "#fafbfa",
    /** Tinted bands of the home page. */
    band: "#f4f6f5",
    border: "#dfe4e1",
    input: "#d0d7d3",
    line: "#e9edeb",
    ink: "#0e1412",
    muted: "#5a6560",
    faint: "#8d9691",
    /** The brand's slash, between NSH and the product. */
    slash: "#c0c9c4",
    /** The accent as text and lines: the mark's green, deepened until small text reads on white (5.4:1). */
    citrus: "#287a09",
    /** The accent as a small fill: dots, a live light. */
    citrusFill: "#62dc2e",
    /** The site's primary button: ink on the page, and the text on it. */
    solid: "#0e1412",
    solidHover: "#26302b",
    onSolid: "#ffffff",
    highlight: "#ffffff",
    hover: "#0000000a",
    /** A card's soft shadow under its top light. */
    cardShadow: "inset 0 1px 0 #ffffff, 0 1px 2px #0e18140d, 0 8px 24px -12px #0e181414",
    raisedShadow: "inset 0 1px 0 #ffffff, inset 0 -1px 0 #00000006, 0 1px 2px #0e18140d",
    insetShadow: "inset 0 1px 2px #0e18140d",
    thumb: "linear-gradient(180deg, #ffffff, #ffffffcf)",
    thumbShadow: "inset 0 1px 0 #ffffff, inset 0 -1px 0 #0000000f, 0 1px 3px #0e181424",
    code: {
      bg: "#f7f9f8",
      fg: "#14201a",
      keyword: "#1d55d6",
      string: "#287a09",
      comment: "#7d8983",
      fn: "#14201a",
      type: "#6b3fd0",
      number: "#8a5a00",
      property: "#4c5a54",
      punct: "#65716b",
    },
  },
  dark: {
    ground: "#0a0c0c",
    heroTop: "#0a0c0c",
    heroBottom: "#0a0c0c",
    card: "#111414",
    inset: "#070909",
    raised: "#1b201f",
    sidebar: "#0a0c0c",
    band: "#0f1212",
    border: "#252b29",
    input: "#303735",
    line: "#1c2120",
    ink: "#f2f5f3",
    muted: "#98a39d",
    faint: "#7a857f",
    slash: "#3a4340",
    citrus: "#62dc2e",
    citrusFill: "#62dc2e",
    solid: "#f2f5f3",
    solidHover: "#ffffff",
    onSolid: "#0a0c0c",
    highlight: "#ffffff0d",
    hover: "#ffffff09",
    cardShadow: "inset 0 1px 0 #ffffff0d, 0 1px 2px #0000004d, 0 12px 32px -16px #00000080",
    raisedShadow: "inset 0 1px 0 #ffffff14, 0 1px 2px #00000073",
    insetShadow: "inset 0 1px 3px #00000059",
    thumb: "linear-gradient(180deg, #ffffff20, #ffffff16)",
    thumbShadow: "inset 0 1px 0 #ffffff38, inset 0 -1px 0 #00000033, 0 1px 3px #00000059",
    code: {
      bg: "#0f1212",
      fg: "#dfe6e2",
      keyword: "#86adff",
      string: "#9bd886",
      comment: "#71807a",
      fn: "#dfe6e2",
      type: "#b795ff",
      number: "#ffd057",
      property: "#b4c1bb",
      punct: "#8a958f",
    },
  },
};

