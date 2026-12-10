import { describe, expect, it } from "vitest";
import { luckyHour } from "./taoist";

describe("lucky hour cells", () => {
  it("splits the hour name, its character and its range", () => {
    expect(luckyHour("Tý (23-1)")).toEqual({ name: "Tý", han: "子", range: "23–1h" });
    expect(luckyHour("Dậu (17-19)")).toEqual({ name: "Dậu", han: "酉", range: "17–19h" });
  });

  it("keeps text it does not understand", () => {
    expect(luckyHour("Giờ lạ")).toEqual({ name: "Giờ lạ", han: "", range: "" });
  });
});
