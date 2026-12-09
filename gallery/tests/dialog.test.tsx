// The Dialog page in a browser: one Escape from a focused field closes a
// form dialog (NSH's fields would take the first Escape to leave the field;
// the library's dialogs take it).

import { describe, expect, test } from "nsh/test";
import { openPage, TIMEOUT } from "./gallery";

/** The open "Edit profile" dialog (the page's hero draws its panel in place). */
const PANEL = "role:dialog[Edit profile]";

describe("Dialog", () => {
  test("one Escape closes a form dialog from its focused field", async () => {
    const app = await openPage("Dialog");
    await app.press("role:button[Edit profile]");
    await app.waitFor(PANEL);
    // Typed into Name, which has the focus then.
    await app.type(`${PANEL} >> text:Pedro Duarte`, "z");
    await app.keyboard.press("escape");
    await app.waitFor("role:dialog", { state: "gone" });
    expect(app.shows("text:Profile saved")).toBe(false);
  }, TIMEOUT);
});
