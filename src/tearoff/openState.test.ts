import { describe, expect, it } from "vitest";
import { readOpen, saveOpen } from "./openState";

function memory() {
  const values = new Map<string, string>();
  return { getItem: (key: string) => values.get(key) ?? null, setItem: (key: string, value: string) => void values.set(key, value) };
}

describe("feng shui section state", () => {
  it("starts open and remembers being collapsed", () => {
    const storage = memory();
    expect(readOpen(storage)).toBe(true);
    saveOpen(storage, false);
    expect(readOpen(storage)).toBe(false);
    saveOpen(storage, true);
    expect(readOpen(storage)).toBe(true);
  });
});
