import { describe, expect, it } from "vitest";
import { parseFocus } from "./focus";

describe("parseFocus", () => {
  it("opens the tab of a widget", () => {
    expect(parseFocus("clock")).toEqual({ tab: "widget", widget: "clock" });
  });

  it("opens the about tab, with the coffee code only when asked for it", () => {
    expect(parseFocus("about")).toEqual({ tab: "about", coffee: false });
    expect(parseFocus("donate")).toEqual({ tab: "about", coffee: true });
  });

  it("ignores anything else", () => {
    expect(parseFocus("other")).toBeNull();
    expect(parseFocus(null)).toBeNull();
  });
});
