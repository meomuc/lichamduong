import { describe, expect, test } from "vitest";
import type { DayDetail } from "../shared/types";
import { stateFor, withDetail, withError, type DetailStore } from "./detailStore";

const detail = (date: string) => ({ date }) as DayDetail;
const empty: DetailStore = {};

describe("day detail store", () => {
  test("a late answer for an old day does not replace the current day", () => {
    const store = withDetail(withDetail(empty, "2026-12-11", detail("2026-12-11")), "2026-12-10", detail("2026-12-10"));
    expect(stateFor(store, "2026-12-11")).toMatchObject({ detail: { date: "2026-12-11" }, isLoading: false });
  });

  test("a late failure for an old day leaves the current day alone", () => {
    const store = withError(withDetail(empty, "2026-12-11", detail("2026-12-11")), "2026-12-10", "mất mạng");
    expect(stateFor(store, "2026-12-11")).toMatchObject({ error: null, isLoading: false });
  });

  test("a day without an answer is loading", () => {
    expect(stateFor(empty, "2026-12-10")).toEqual({ detail: null, error: null, isLoading: true });
  });

  test("a failed refresh keeps the data already shown", () => {
    const store = withError(withDetail(empty, "2026-12-10", detail("2026-12-10")), "2026-12-10", "mất mạng");
    expect(stateFor(store, "2026-12-10")).toMatchObject({ detail: { date: "2026-12-10" }, error: "mất mạng" });
  });
});
