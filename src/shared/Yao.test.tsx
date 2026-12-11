import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { Yao } from "./Yao";

const widths = (split?: number) =>
  [...renderToStaticMarkup(
    <svg>
      <Yao lines={[false]} cx={50} y={10} width={24} height={4} gap={3} split={split} fill="red" />
    </svg>,
  ).matchAll(/width="([\d.]+)"/g)].map((match) => Number(match[1]));

describe("Yao", () => {
  it("splits a broken line by a fifth of its width by default", () => {
    expect(widths().map((width) => width.toFixed(1))).toEqual(["9.6", "9.6"]);
  });

  it("keeps the split a caller asks for", () => {
    expect(widths(4)).toEqual([10, 10]);
  });
});
