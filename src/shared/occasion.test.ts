import { describe, expect, it } from "vitest";
import { occasionOf } from "./occasion";

describe("seal occasions", () => {
  it("stamps the full moon and the first day of the lunar month", () => {
    expect(occasionOf(15, null)).toEqual({ han: "望", label: "Ngày Rằm" });
    expect(occasionOf(1, null)).toEqual({ han: "朔", label: "Mùng 1" });
  });

  it("stamps the day a solar term starts", () => {
    expect(occasionOf(14, "Đông Chí")).toEqual({ han: "冬至", label: "Tiết Đông Chí" });
  });

  it("prefers the lunar day when both fall together", () => {
    expect(occasionOf(15, "Đông Chí")?.han).toBe("望");
  });

  it("leaves ordinary days alone", () => {
    expect(occasionOf(3, null)).toBeNull();
  });
});
