// The Shimmer page in a browser, still under reduced motion: no highlight
// sweeps, so only the words show, once each, and they read as plain text.

import { describe, expect, test } from "nsh/test";
import { openPage, TIMEOUT } from "./gallery";

describe("Shimmer", () => {
  test("under reduced motion it is still: the words show once, without the highlight's copy", async () => {
    // A manual clock holds the assistant's steps at its first, "Thinking…".
    const app = await openPage("Shimmer", { reducedMotion: true, clock: {} });
    // The hero's and the medium weight's.
    expect(app.count("text:Thinking…")).toBe(2);
    // One for each of the four sizes.
    expect(app.count("text:Generating…")).toBe(4);
    // The status line's and the one in the scope that stills it.
    expect(app.count("text:Syncing 3 of 12 files…")).toBe(2);
    expect(app.count("text:Preparing your report…")).toBe(1);
    expect(app.count("text:Reading the quarterly report and the notes from last week’s review…")).toBe(1);
    // Time passing moves nothing: the same words, the same count.
    await app.clock!.runFor(1000);
    expect(app.count("text:Generating…")).toBe(4);
  }, TIMEOUT);

  test("the words are text a screen reader reads, in the page's order", async () => {
    const app = await openPage("Shimmer", { reducedMotion: true, clock: {} });
    const texts = app.texts();
    const at = texts.indexOf("Thinking…");
    expect(at).toBeGreaterThan(-1);
    // Read once: the copy does not follow the words.
    expect(texts[at + 1]).not.toBe("Thinking…");
    expect(texts.filter((t) => t === "Generating…")).toHaveLength(4);
  }, TIMEOUT);

  test("the assistant's steps follow each other, then its answer", async () => {
    const app = await openPage("Shimmer", { reducedMotion: true, clock: {} });
    await app.clock!.runFor(2400);
    await app.waitFor("text:Searching 4 sources…");
    expect(app.count("text:Searching 4 sources…")).toBe(1);
    await app.clock!.runFor(4800);
    await app.waitFor("text:/^Revenue grew 12%/");
  }, TIMEOUT);
});
