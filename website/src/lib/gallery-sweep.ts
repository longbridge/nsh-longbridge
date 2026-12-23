// The appearance change's sweep on the gallery's pages, as the home page has it
// (`theme-sweep.ts`). `scripts/gallery-heads.ts` adds this script to them; the
// gallery calls `sweepAppearance` when the visitor picks an appearance in its
// header (`chooseAppearance`, `gallery/theme.ts`).

import { parseColor } from '../../../gallery/ui/color';
import { nebulaColors } from './nebula-colors';
import { presets } from './theme-css';
import { prepareSweep, sweepTheme } from './theme-sweep';

const KEY = 'nsh-longbridge:theme';

const systemDark = matchMedia('(prefers-color-scheme: dark)');
const isDark = (appearance: string) => appearance === 'dark' || (appearance !== 'light' && systemDark.matches);

/** The theme the gallery saved (`gallery/sync.ts`). */
function saved(): { preset?: string; appearance?: string } {
  try {
    return JSON.parse(localStorage.getItem(KEY) || '{}') || {};
  } catch {
    return {};
  }
}

/** What was pressed last, with the pointer or a key: the switch, when the gallery calls. */
let pressed: Element = document.documentElement;
for (const type of ['pointerdown', 'keydown']) addEventListener(type, (e) => (pressed = e.target as Element), true);

// The gallery draws its own elements: the switch's are told by their label.
addEventListener(
  'pointerover',
  (e) => {
    if ((e.target as Element).closest('[aria-label="Appearance"]')) prepareSweep();
  },
  { passive: true },
);

Object.assign(window, {
  sweepAppearance(appearance: string, change: () => void) {
    const theme = saved();
    if (isDark(appearance) === isDark(theme.appearance ?? 'system')) {
      change();
      return;
    }
    const preset = presets.find((p) => p.id === theme.preset) ?? presets[0];
    const primary = preset.file?.cssVars.light?.primary;
    sweepTheme(change, pressed, isDark(appearance), nebulaColors(preset.id, primary ? parseColor(primary) : null));
  },
});
