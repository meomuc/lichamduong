const KEYS = { fengshui: "tearoff.fengshuiOpen", bestDays: "tearoff.bestDaysOpen", age: "tearoff.ageOpen" };

export type Section = keyof typeof KEYS;

type Store = Pick<Storage, "getItem" | "setItem">;

/** Mặc định mở; chỉ gập khi người dùng đã gập. */
export const readOpen = (storage: Store, section: Section = "fengshui"): boolean => storage.getItem(KEYS[section]) !== "0";

export const saveOpen = (storage: Store, isOpen: boolean, section: Section = "fengshui"): void => storage.setItem(KEYS[section], isOpen ? "1" : "0");
