// The Command page in a browser: typing filters the rows and emphasizes
// what matched, the arrow keys move the highlight, Return chooses, the empty
// state shows; the ⌘K palette opens from its button, and Escape first
// clears its query, then closes it.

import { beforeEach, describe, expect, test } from "nsh/test";
import type { App } from "nsh/test";
import { openPage, TIMEOUT } from "./gallery";

/** The hero's command and its search field (named by its placeholder). */
const LIST = "role:listbox[Commands]";
const FIELD = "label:Type a command or search…";
const PALETTE = "role:dialog[Command palette]";
const EMPTY = "text:No items found.";

const rows = ["Calendar", "Search Emoji", "Calculator", "Profile", "Billing", "Settings"];

/** The palette's own search field (the hero's has the same placeholder). */
const PALETTE_FIELD = `${PALETTE} >> ${FIELD}`;

/**
 * The rows of `list` that wear the highlight's fill. A transparent row has
 * no `backgroundColor`: `undefined` headless, `null` in a browser.
 */
function highlighted(app: App, list = LIST): string[] {
  return rows.filter((row) => {
    const selector = `${list} >> role:option[${row}]`;
    return app.shows(selector) && app.viewStyle(selector)?.backgroundColor != null;
  });
}

describe("Command", () => {
  let app: App;
  beforeEach(async () => {
    app = await openPage("Command");
  }, TIMEOUT);

  test("typing filters the rows by label and keywords, and emphasizes what matched", async () => {
    expect(app.count(`${LIST} >> role:option`)).toBe(6);
    await app.type(FIELD, "cal");
    await app.waitUntil(() => app.count(`${LIST} >> role:option`) === 2);
    expect(app.shows(`${LIST} >> role:option[Calendar]`)).toBe(true);
    expect(app.shows(`${LIST} >> role:option[Calculator]`)).toBe(true);
    expect(app.spanStyle(`${LIST} >> role:option[Calendar] >> text:Cal`).fontWeight).toBe(600);
    expect(app.spanStyle(`${LIST} >> role:option[Calendar] >> text:endar`).fontWeight).toBe(400);
    // A keyword finds its row, whose label has nothing to emphasize.
    await app.clear(FIELD);
    await app.type(FIELD, "invoice");
    await app.waitUntil(() => app.count(`${LIST} >> role:option`) === 1);
    expect(app.shows(`${LIST} >> role:option[Billing]`)).toBe(true);
  });

  test("the arrow keys move the highlight, past the disabled row", async () => {
    // The field takes the focus. A browser's input is not pressed as a view
    // is (`press` finds none to press), so typing nothing focuses it.
    await app.type(FIELD, "");
    expect(highlighted(app)).toEqual(["Calendar"]);
    await app.keyboard.press("down");
    expect(highlighted(app)).toEqual(["Search Emoji"]);
    // Calculator is disabled: the highlight skips it.
    await app.keyboard.press("down");
    expect(highlighted(app)).toEqual(["Profile"]);
    await app.keyboard.press("up");
    expect(highlighted(app)).toEqual(["Search Emoji"]);
  });

  test("while nothing matches, the empty state shows", async () => {
    // The "No match" demo below shows it from the start.
    const before = app.count(EMPTY);
    await app.type(FIELD, "xyz");
    await app.waitUntil(() => app.count(`${LIST} >> role:option`) === 0);
    expect(app.count(EMPTY)).toBe(before + 1);
    await app.clear(FIELD);
    await app.waitUntil(() => app.count(`${LIST} >> role:option`) === 6);
    expect(app.count(EMPTY)).toBe(before);
  });

  describe("CommandDialog", () => {
    describe("opened by a press on its button", () => {
      beforeEach(async () => {
        await app.press("role:button[/^Search…/]");
        await app.waitFor(PALETTE);
      });

      test("opens with the search field focused, and Return chooses the highlighted row", async () => {
        // The field has the focus: the keys go to it.
        await app.keyboard.press("b");
        await app.waitUntil(() => app.value(PALETTE_FIELD) === "b");
        await app.type(PALETTE_FIELD, "ill");
        await app.waitUntil(() => app.count(`${PALETTE} >> role:option`) === 1);
        await app.keyboard.press("enter");
        await app.waitFor(PALETTE, { state: "gone" });
        await app.waitFor("text:Ran: billing");
      });

      test("the arrow keys and Return choose another row", async () => {
        // The keys go to the field (focused here whether or not opening
        // focused it: the test above checks that).
        await app.type(PALETTE_FIELD, "");
        await app.keyboard.press("down");
        expect(highlighted(app, PALETTE)).toEqual(["Search Emoji"]);
        await app.keyboard.press("enter");
        await app.waitFor(PALETTE, { state: "gone" });
        await app.waitFor("text:Ran: emoji");
      });
    });

    test("Escape clears the query first, then closes it, and the focus goes back to the button", async () => {
      // Opened from the keyboard: a press does not give a button the focus
      // (as on macOS), so the button has it to get back only then. It is
      // the next stop after the hero's field.
      await app.type(FIELD, "");
      await app.keyboard.press("tab");
      await app.keyboard.press("enter");
      await app.waitFor(PALETTE);
      await app.type(PALETTE_FIELD, "pro");
      await app.waitUntil(() => app.count(`${PALETTE} >> role:option`) === 1);
      await app.keyboard.press("escape");
      await app.waitUntil(() => app.value(PALETTE_FIELD) === "");
      expect(app.shows(PALETTE)).toBe(true);
      expect(app.count(`${PALETTE} >> role:option`)).toBe(6);
      await app.keyboard.press("escape");
      await app.waitFor(PALETTE, { state: "gone" });
      // Nothing was chosen.
      expect(app.shows("text:/^Ran: /")).toBe(false);
      // The button has the focus again: Return opens the palette.
      await app.keyboard.press("enter");
      await app.waitFor(PALETTE);
    });
  });
});
