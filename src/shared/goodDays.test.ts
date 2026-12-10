import { describe, expect, it } from "vitest";
import { indexByDate, isPending, monthKey, monthsOf, statusOf, tierOf, type GoodDay } from "./goodDays";

const day = (date: string, rating = "Hoàn hảo"): GoodDay => ({ date, rating, lunar: "1/1", canChi: "", duty: "", kind: "", goodStars: "", badStars: "" });

describe("good days", () => {
  it("splits ratings into two levels that can be told apart", () => {
    expect(["Hoàn hảo", "Gần như hoàn hảo", "Tuyệt vời"].map(tierOf)).toEqual(["top", "top", "top"]);
    expect(["Rất tốt", "Khá tốt", "Hạng lạ"].map(tierOf)).toEqual(["good", "good", "good"]);
  });

  it("asks for each month once, including a week that spans two", () => {
    expect(monthKey("2026-12-31")).toBe("2026-12");
    expect(monthsOf(["2026-12-28", "2026-12-31", "2027-01-03"])).toEqual(["2026-12", "2027-01"]);
  });

  it("looks a date up across the loaded months only", () => {
    const store = { "2026-12": { days: [day("2026-12-17")] }, "2027-01": { days: [day("2027-01-05")] } };
    expect([...indexByDate(store, ["2026-12"]).keys()]).toEqual(["2026-12-17"]);
    expect(indexByDate(store, ["2026-12", "2027-01"]).get("2027-01-05")?.rating).toBe("Hoàn hảo");
  });

  it("knows a request is still running even when old days are shown", () => {
    expect(isPending({ "2026-12": { days: [], pending: true } }, ["2026-12"])).toBe(true);
    expect(isPending({ "2026-12": { days: [] }, "2027-01": { pending: true } }, ["2026-12"])).toBe(false);
  });

  it("reports loading until every month answered, then the first error", () => {
    expect(statusOf({}, ["2026-12"])).toEqual({ state: "loading", error: "" });
    expect(statusOf({ "2026-12": { days: [] } }, ["2026-12", "2027-01"]).state).toBe("loading");
    expect(statusOf({ "2026-12": { days: [] }, "2027-01": { error: "mất mạng" } }, ["2026-12", "2027-01"])).toEqual({ state: "error", error: "mất mạng" });
    expect(statusOf({ "2026-12": { days: [] } }, ["2026-12"]).state).toBe("ready");
  });
});
