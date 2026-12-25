// The hero's colors for each preset (`backdrop.ts`, `light.ts`; first made
// for the nebula, `nebula.ts`): five stops in Oklab, in the Nocturne
// gradient's order. The light takes the near black for its ground, the
// bright tone for its rays, the pale light for its core and the accent for
// a few motes. They are:
//
// 1. a near black of the hue;
// 2. the deep tone of the primary;
// 3. a bright tone, the primary turned warmer;
// 4. a pale, warm light for the hottest parts;
// 5. an accent across the wheel, in the brightest cores.
//
// The lightness and the chroma follow Nocturne's; the hues start from the
// preset's primary. Neutral is NSH's green, and so is the `nsh` style. They are the same in both appearances: the hero stays dark in the light one too,
// so the white sheet and the controls on it keep their contrast.

import { toHex, type Lab } from '../../../gallery/ui/color';

/** A stop: lightness, chroma, and the hue: degrees from the primary's, or fixed (`'=85'`). */
type Stop = [number, number, number | `=${number}`];

const SETS: Record<string, Stop[]> = {
  // Deep teal to the brand's cyan, turned toward its mint, a pale mint light, an azure accent.
  longbridge: [[0.16, 0.035, 10], [0.37, 0.075, 4], [0.78, 0.135, -14], [0.92, 0.08, -30], [0.6, 0.15, '=235']],
  // Plum to violet, a lilac light, a magenta accent.
  violet: [[0.16, 0.05, 5], [0.36, 0.17, 0], [0.68, 0.18, -10], [0.88, 0.08, 15], [0.62, 0.2, '=340']],
  // Azure toward cyan, a cream light, a violet accent.
  blue: [[0.16, 0.04, 5], [0.36, 0.15, 8], [0.7, 0.15, -28], [0.88, 0.09, '=85'], [0.58, 0.21, '=295']],
  // NSH's green, the mark's: a near black, a deep green, the glass's green, a pale light, a sky accent.
  neutral: [[0.15, 0.014, '=155'], [0.38, 0.1, '=140'], [0.72, 0.2, '=139'], [0.92, 0.12, '=132'], [0.76, 0.13, '=232']],
};

/** The nebula's five colors (hex) for the preset `id` with primary `primary`. */
export function nebulaColors(id: string, primary: Lab | null): string[] {
  const gray = !primary || Math.hypot(primary.a, primary.b) < 0.03;
  const set = SETS[gray || id === 'nsh' ? 'neutral' : id] ?? SETS.neutral;
  const hue = primary ? (Math.atan2(primary.b, primary.a) * 180) / Math.PI : 0;
  return set.map(([l, c, h]) => {
    const deg = typeof h === 'number' ? hue + h : Number(h.slice(1));
    const r = (deg * Math.PI) / 180;
    return toHex({ l, a: c * Math.cos(r), b: c * Math.sin(r), alpha: 1 });
  });
}
