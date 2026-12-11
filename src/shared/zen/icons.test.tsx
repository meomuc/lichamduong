import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { BodhiLeaf, DharmaWheel, EndlessKnot, Enso, Lotus, LotusBud, TempleBell } from "./icons";

const icons = { DharmaWheel, Lotus, LotusBud, EndlessKnot, Enso, BodhiLeaf, TempleBell };
const plain = (markup: string) => markup.replace(/ (class|width|height)="[^"]*"/g, "");

describe.each(Object.entries(icons))("%s", (_, Icon) => {
  it("draws a thin round line in the text color by default", () => {
    const markup = renderToStaticMarkup(<Icon />);
    expect(markup).toContain('stroke="currentColor"');
    expect(markup).toContain('stroke-width="1.25"');
    expect(markup).toContain('stroke-linecap="round"');
    expect(markup).toContain('vector-effect="non-scaling-stroke"');
    expect(markup).toContain('aria-hidden="true"');
  });

  it("takes a size, a color and a line width", () => {
    const markup = renderToStaticMarkup(<Icon size={40} color="red" strokeWidth={1.5} />);
    expect(markup).toContain('width="40"');
    expect(markup).toContain('height="40"');
    expect(markup).toContain('stroke="red"');
    expect(markup).toContain('stroke-width="1.5"');
  });
});

describe("the set", () => {
  it("gives every symbol its own shape", () => {
    const drawn = Object.values(icons).map((Icon) => plain(renderToStaticMarkup(<Icon />)));
    expect(new Set(drawn).size).toBe(drawn.length);
  });

  it("gives the wheel eight spokes", () => {
    expect(renderToStaticMarkup(<DharmaWheel />).match(/<line /g)).toHaveLength(8);
  });
});
