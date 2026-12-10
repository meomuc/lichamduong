import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import type { Selection } from "./types";

/** Đăng ký sự kiện Tauri trong effect, tự hủy khi unmount. */
export function useTauriEvent<T>(name: string, handler: (payload: T) => void): void {
  useEffect(() => {
    const unlisten = listen<T>(name, (event) => handler(event.payload));
    return () => {
      void unlisten.then((stop) => stop());
    };
    // `handler` chỉ gọi setState nên bản đầu tiên luôn còn đúng.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [name]);
}

/** Bỏ gói tin cũ hơn cái đang giữ. */
const newer = (current: Selection | null, next: Selection): Selection =>
  current && current.revision > next.revision ? current : next;

export function useSelection(): { selection: Selection | null; error: string; select: (date: string) => void } {
  const [selection, setSelection] = useState<Selection | null>(null);
  const [error, setError] = useState("");

  useTauriEvent<Selection>("date-changed", (payload) => setSelection((current) => newer(current, payload)));
  useTauriEvent<string>("today-changed", (today) => setSelection((current) => current && { ...current, today }));

  useEffect(() => {
    invoke<Selection>("get_selection").then(
      (payload) => setSelection((current) => newer(current, payload)),
      (e) => setError(String(e)),
    );
  }, []);

  const select = (date: string) => {
    invoke("select_date", { date }).then(
      () => setError(""),
      (e) => setError(String(e)),
    );
  };

  return { selection, error, select };
}

/** Tăng mỗi khi danh sách nhắc nhở thay đổi, dùng làm dependency để tải lại. */
export function useRemindersVersion(): number {
  const [version, setVersion] = useState(0);
  useTauriEvent("reminders-changed", () => setVersion((v) => v + 1));
  return version;
}
