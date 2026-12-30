import { describe, expect, it } from "vitest";
import { formatKeyboardEvent, matchesShortcut, parseShortcut } from "./useShortcuts";

describe("useShortcuts helpers", () => {
  it("parses standard shortcuts with modifiers", () => {
    expect(parseShortcut("Ctrl+Shift+2")).toEqual({
      key: "2",
      ctrl: true,
      shift: true,
      alt: false,
      meta: false,
    });
    expect(parseShortcut("Ctrl+,")).toEqual({
      key: ",",
      ctrl: true,
      shift: false,
      alt: false,
      meta: false,
    });
    expect(parseShortcut("SingleKey")).toBeNull();
  });

  it("matches KeyboardEvents using digit codes even when Shift alters e.key", () => {
    const evt = new KeyboardEvent("keydown", {
      key: "@",
      code: "Digit2",
      ctrlKey: true,
      shiftKey: true,
    });
    expect(matchesShortcut(evt, "Ctrl+Shift+2")).toBe(true);
    expect(matchesShortcut(evt, "Ctrl+Shift+3")).toBe(false);
    expect(formatKeyboardEvent(evt)).toBe("Ctrl+Shift+2");
  });

  it("rejects modifier-only and unmodified presses in recorder", () => {
    expect(formatKeyboardEvent(new KeyboardEvent("keydown", { key: "Control", ctrlKey: true }))).toBeNull();
    expect(formatKeyboardEvent(new KeyboardEvent("keydown", { key: "a", code: "KeyA" }))).toBeNull();
  });
});
