import { describe, expect, it } from "vitest";
import { latestSender, merge, type Patch } from "./latest";

function setup() {
  const sent: Patch[] = [];
  const finish: ((error?: string) => void)[] = [];
  const idle: string[] = [];
  const sender = latestSender(
    (patch) => {
      sent.push(patch);
      return new Promise<void>((resolve, reject) => finish.push((error) => (error ? reject(error) : resolve())));
    },
    (error) => idle.push(error),
  );
  const settle = () => new Promise((resolve) => setTimeout(resolve));
  return { sender, sent, finish, idle, settle };
}

describe("merge", () => {
  it("merges nested objects, replaces values and keeps null", () => {
    const base = { widgets: { calendar: { opacity: 50, hoverOpacity: 80 } } };
    const patch = { widgets: { calendar: { hoverOpacity: null }, tearoff: { scale: 90 } } };
    expect(merge(base, patch)).toEqual({ widgets: { calendar: { opacity: 50, hoverOpacity: null }, tearoff: { scale: 90 } } });
    expect(base.widgets.calendar.hoverOpacity).toBe(80);
  });
});

describe("latestSender", () => {
  it("sends one at a time and folds what arrives meanwhile", async () => {
    const { sender, sent, finish, idle, settle } = setup();
    sender.push({ a: 1 });
    sender.push({ a: 2 });
    sender.push({ b: 3 });
    expect(sent).toEqual([{ a: 1 }]);
    expect(sender.busy()).toBe(true);

    finish[0]();
    await settle();
    expect(sent).toEqual([{ a: 1 }, { a: 2, b: 3 }]);
    expect(idle).toEqual([]);

    finish[1]();
    await settle();
    expect(sender.busy()).toBe(false);
    expect(idle).toEqual([""]);
  });

  it("reports a failure and accepts later changes", async () => {
    const { sender, sent, finish, idle, settle } = setup();
    sender.push({ a: 1 });
    finish[0]("hỏng");
    await settle();
    expect(idle).toEqual(["hỏng"]);
    sender.push({ a: 2 });
    expect(sent).toHaveLength(2);
  });
});
