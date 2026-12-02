// The Sheet page in a browser: a trigger opens its sheet with the focus in
// the panel, Tab keeps it there, Escape and the "×" close it and give the
// focus back to the trigger, and each side's panel sits at its edge.

import { describe, expect, test } from "nsh/test";
import { box, HEIGHT, openPage, WIDTH } from "./gallery";

/** `sheet-max-width`: a side panel's widest. */
const SIDE_MAX = 384;

describe("Sheet", () => {
  test("the focus moves into the panel as it opens, and Return presses its first control", async () => {
    const app = await openPage("Sheet");
    await app.press("role:button[Bottom]");
    await app.waitFor("role:dialog[Share this page]");
    // "Copy link" is its first control: the focus is on it.
    await app.keyboard.press("enter");
    await app.waitFor("text:Link copied");
    await app.waitFor("role:dialog", { state: "gone" });
  });

  test("Tab stays inside the panel", async () => {
    const app = await openPage("Sheet");
    await app.press("role:button[Bottom]");
    await app.waitFor("role:dialog[Share this page]");
    // Copy link, Cancel, then around to Copy link again, never the page's.
    for (let i = 0; i < 4; i++) await app.keyboard.press("tab");
    expect(app.shows("role:dialog[Share this page]")).toBe(true);
    await app.keyboard.press("enter");
    await app.waitFor("text:Link copied");
    await app.waitFor("role:dialog", { state: "gone" });
  });

  test("Shift+Tab goes around the other way, inside the panel", async () => {
    const app = await openPage("Sheet");
    await app.press("role:button[Bottom]");
    await app.waitFor("role:dialog[Share this page]");
    // Back from Copy link: Cancel, the panel's last control.
    await app.keyboard.press("shift+tab");
    await app.keyboard.press("enter");
    await app.waitFor("role:dialog", { state: "gone" });
    expect(app.shows("text:Link copied")).toBe(false);
  });

  test("Escape closes it and the focus goes back to the trigger", async () => {
    const app = await openPage("Sheet");
    await app.press("role:button[Bottom]");
    await app.waitFor("role:dialog[Share this page]");
    await app.keyboard.press("escape");
    await app.waitFor("role:dialog", { state: "gone" });
    // The trigger has the focus: Return opens the sheet again.
    await app.keyboard.press("enter");
    await app.waitFor("role:dialog[Share this page]");
  });

  test("the × closes it and the focus goes back to the trigger", async () => {
    const app = await openPage("Sheet");
    await app.press("role:button[Right]");
    await app.waitFor("role:dialog[Edit profile]");
    await app.press("label:Close");
    await app.waitFor("role:dialog", { state: "gone" });
    await app.keyboard.press("enter");
    await app.waitFor("role:dialog[Edit profile]");
  });

  describe("each side's panel sits at its edge", () => {
    test("right: at the window's right edge, as tall as the window", async () => {
      const app = await openPage("Sheet", { reducedMotion: true });
      await app.press("role:button[Right]");
      await app.waitFor("role:dialog[Edit profile]");
      // The "×" sits 16 inside the panel's right edge, at the top.
      const close = box(app, "label:Close");
      expect(close.x + close.width).toBeGreaterThan(WIDTH - 24);
      expect(close.x + close.width).toBeLessThanOrEqual(WIDTH);
      expect(close.y).toBeLessThan(32);
      // The title starts inside a panel at most `SIDE_MAX` wide.
      expect(box(app, "role:header[Edit profile]").x).toBeGreaterThanOrEqual(WIDTH - SIDE_MAX);
    });

    test("left: at the window's left edge", async () => {
      const app = await openPage("Sheet", { reducedMotion: true });
      await app.press("role:button[Left]");
      await app.waitFor("role:dialog[Mail]");
      const inbox = box(app, "role:button[Inbox]");
      expect(inbox.x).toBeLessThanOrEqual(16);
      expect(inbox.x + inbox.width).toBeLessThanOrEqual(SIDE_MAX);
      const close = box(app, "label:Close");
      expect(close.x + close.width).toBeLessThanOrEqual(SIDE_MAX);
    });

    test("top: at the window's top, as wide as the window", async () => {
      const app = await openPage("Sheet", { reducedMotion: true });
      await app.press("role:button[Top]");
      await app.waitFor("role:dialog[Search]");
      expect(box(app, "role:header[Search]").y).toBeLessThan(32);
      const field = box(app, "text:Type to search…");
      expect(field.x).toBeLessThanOrEqual(16);
      expect(field.x + field.width).toBeGreaterThanOrEqual(WIDTH - 16);
      expect(field.y + field.height).toBeLessThan(HEIGHT / 2);
    });

    test("bottom: at the window's bottom, as wide as the window", async () => {
      const app = await openPage("Sheet", { reducedMotion: true });
      await app.press("role:button[Bottom]");
      await app.waitFor("role:dialog[Share this page]");
      const title = box(app, "role:header[Share this page]");
      expect(title.x).toBeLessThanOrEqual(16);
      expect(title.y).toBeGreaterThan(HEIGHT / 2);
      const cancel = box(app, "role:button[Cancel]");
      expect(cancel.y + cancel.height).toBeGreaterThan(HEIGHT - 24);
      expect(cancel.y + cancel.height).toBeLessThanOrEqual(HEIGHT);
    });
  });
});
