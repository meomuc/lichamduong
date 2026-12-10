export type Patch = Record<string, unknown>;

const isObject = (value: unknown): value is Patch => typeof value === "object" && value !== null && !Array.isArray(value);

/** Gộp sâu, không sửa đối số. `null` là giá trị, không phải "bỏ qua". */
export function merge<T extends object>(base: T, patch: Patch): T {
  const result = { ...base } as Patch;
  for (const [key, value] of Object.entries(patch)) {
    const current = result[key];
    result[key] = isObject(value) && isObject(current) ? merge(current, value) : value;
  }
  return result as T;
}

/**
 * Gửi lần lượt từng thay đổi; phần đến trong lúc chờ được gộp lại, nên kéo
 * slider không dồn hàng trăm lệnh ghi file. `onIdle` nhận lỗi cuối cùng (nếu có).
 */
export function latestSender(send: (patch: Patch) => Promise<unknown>, onIdle: (error: string) => void) {
  let pending: Patch | null = null;
  let sending = false;
  let failure = "";

  const next = () => {
    if (!pending) {
      sending = false;
      const error = failure;
      failure = "";
      onIdle(error);
      return;
    }
    const patch = pending;
    pending = null;
    sending = true;
    send(patch).then(next, (error) => {
      failure = String(error);
      next();
    });
  };

  return {
    push(patch: Patch) {
      pending = pending ? merge(pending, patch) : patch;
      if (!sending) next();
    },
    busy: () => sending,
  };
}
