// The window's width classes the gallery lays out by.

import { signal, windowSize } from "nsh";
import { solo } from "../router";

/** Below this width the sidebar goes behind a button and tables drop a column. */
export const compact = () => windowSize().width < 900;

/** Phone widths: the header keeps its essentials. */
export const narrow = () => windowSize().width < 640;

/** The smallest phones: the header's brand keeps the logo without the "NSH" beside it. */
export const tiny = () => windowSize().width < 380;

/** The page's side margins, the sidebar's width and a page's widest column (its margins in it), as the shell lays them out. */
export const pagePadding = () => (compact() ? 20 : 48);
export const SIDEBAR_WIDTH = 248;
export const PAGE_WIDTH = 1040;

/** The width a page's content has: the window less the sidebar (none with `?solo`) and the margins (`wide` pages go to 1280). */
export const contentWidth = (wide = false) =>
  Math.min(wide ? 1280 : PAGE_WIDTH, windowSize().width - (compact() || solo() ? 0 : SIDEBAR_WIDTH)) - 2 * pagePadding();

/** The width of each of `columns` columns `gap` apart in `width`. */
export const columnWidth = (width: number, columns: number, gap: number) => Math.floor((width - gap * (columns - 1)) / columns);

/**
 * How far the page has scrolled (a tenth of a second behind at most): what a
 * scene held open (a tooltip, a menu, a popover) checks to show its layer
 * only while the scene is in the window, rather than leave it at the
 * window's edge as the scene scrolls away. Back to 0 on each page.
 */
export const pageScroll = signal(0);

/**
 * Whether a key was pressed anywhere in the window: what a scene that plays by
 * itself (the home page's) checks to stop for good, so it never moves the
 * keyboard focus of someone using the keyboard or a screen reader.
 */
export const keyboardUsed = signal(false);
