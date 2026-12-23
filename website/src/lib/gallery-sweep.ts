// The appearance change's sweep on the gallery's pages, as the home page has it
// (`theme-sweep.ts`). `scripts/gallery-heads.ts` adds this script to them; the
// gallery calls `sweepAppearance` when the visitor picks an appearance in its
// header (`chooseAppearance`, `gallery/theme.ts`).

import { parseColor } from '../../../gallery/ui/color';
import { nebulaColors } from './nebula-colors';
import { presets } from './theme-css';
import { endSweep, prepareSweep, sweepTheme } from './theme-sweep';

const KEY = 'nsh-longbridge:theme';
/** The longest the menu may take to close, in ms. */
const MENU = 500;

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
    endSweep();
    const theme = saved();
    if (isDark(appearance) === isDark(theme.appearance ?? 'system')) {
      change();
      return;
    }
    const preset = presets.find((p) => p.id === theme.preset) ?? presets[0];
    const primary = preset.file?.cssVars.light?.primary;
    const colors = nebulaColors(preset.id, primary ? parseColor(primary) : null);
    const menu = pressed.closest('[role="menu"]');
    if (!menu) {
      sweepTheme(change, pressed, isDark(appearance), colors);
      return;
    }
    // Picked in the menu phones have: once that has closed, so it is not in
    // the page's picture, towards the button it opens from.
    const from = document.querySelector('[aria-label^="Appearance"]') ?? pressed;
    const late = performance.now() + MENU;
    const closed = () => {
      if (menu.isConnected && performance.now() < late) requestAnimationFrame(closed);
      else sweepTheme(change, from, isDark(appearance), colors);
    };
    closed();
  },
});
