const KEY = "tearoff.fengshuiOpen";

type Store = Pick<Storage, "getItem" | "setItem">;

/** Mặc định mở; chỉ gập khi người dùng đã gập. */
export const readOpen = (storage: Store): boolean => storage.getItem(KEY) !== "0";

export const saveOpen = (storage: Store, isOpen: boolean): void => storage.setItem(KEY, isOpen ? "1" : "0");
