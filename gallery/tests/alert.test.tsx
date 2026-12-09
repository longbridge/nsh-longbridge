// The Alert page in a browser: its notices are there from the start, so
// they take `role="none"` and none is announced as an alert; the icon is
// no stop for screen readers; an action sits at the end, beside the text.

import { beforeEach, describe, expect, test } from "nsh/test";
import type { App } from "nsh/test";
import { box, openPage, TIMEOUT } from "./gallery";

/** Every node of an accessibility tree, depth first. */
function nodes(node: ReturnType<App["accessibility"]>): NonNullable<ReturnType<App["accessibility"]>>[] {
  if (!node) return [];
  return [node, ...node.children.flatMap((child) => nodes(child))];
}

describe("Alert", () => {
  let app: App;
  beforeEach(async () => {
    app = await openPage("Alert");
  }, TIMEOUT);

  test("the page's notices take the role they were given, not the alert role", async () => {
    expect(app.shows("text:Payment failed")).toBe(true);
    expect(app.count("role:alert")).toBe(0);
  });

  test("screen readers get the text and the action, not the icon", async () => {
    // The page's nodes: those after the sidebar's last entry (the filter
    // shows "Alert" and "Alert Dialog"). The site's header and sidebar
    // before them draw glyphs of their own.
    const all = nodes(app.accessibility());
    const sidebarEnd = all.findIndex((n) => n.role === "button" && n.name === "Alert Dialog");
    expect(sidebarEnd).toBeGreaterThan(-1);
    const tree = all.slice(sidebarEnd + 1);
    // The action is a named button.
    expect(tree.some((n) => n.role === "button" && n.name === "Update")).toBe(true);
    // No node stands for an icon: no image, nothing named after one.
    const icons = ["circle-check", "octagon-x", "info", "triangle-alert"];
    expect(tree.filter((n) => n.role === "image" || n.role === "img")).toEqual([]);
    expect(tree.filter((n) => icons.includes(n.label ?? "") || icons.includes(n.name))).toEqual([]);
  });

  test("an action sits at the end, beside the title and the description", async () => {
    const title = box(app, "text:Payment failed");
    const description = box(app, "text:Your card was declined. Update your billing details to keep your plan.");
    const action = box(app, "role:button[Update]");
    // In a column of its own after the text's...
    expect(action.x).toBeGreaterThanOrEqual(title.x + title.width);
    expect(action.x).toBeGreaterThanOrEqual(description.x + description.width);
    // ...from the alert's first line, across the title and the description.
    expect(Math.abs(action.y - title.y)).toBeLessThan(8);
    expect(action.y).toBeLessThan(description.y + description.height);
    // The text starts after the icon's column.
    const plain = box(app, "text:Scheduled maintenance");
    const withIcon = box(app, "text:Heads up");
    expect(withIcon.x - plain.x).toBeGreaterThan(0);
  });
});
