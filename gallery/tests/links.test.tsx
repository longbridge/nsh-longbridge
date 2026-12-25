// The gallery's links to other sites open them: `openUrl` needs the `openUrl`
// capability of `nsh.json`, and without it a press on GitHub's button or the
// brand does nothing.

import { describe, expect, test } from "nsh/test";
import { openGallery, TIMEOUT } from "./gallery";

describe("Links", () => {
  test("the header's GitHub button and the brand open their sites", async () => {
    const app = await openGallery();
    await app.press("role:button[GitHub]");
    await app.press("role:link[NSH, nsh.dev]");
    expect(app.openedUrls()).toEqual(["https://github.com/native-shell/nsh-ui", "https://nsh.dev"]);
  }, TIMEOUT);
});
