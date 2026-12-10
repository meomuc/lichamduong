import { Check } from "lucide-react";
import { useId } from "react";
import { THEMES, type SkinId, type ThemeDefinition } from "../shared/themes";

/** Bản thu nhỏ của widget vẽ bằng chính màu và phông của theme. */
function Preview({ theme, accent }: { theme: ThemeDefinition; accent: string }) {
  if (!theme.available) {
    return (
      <span aria-hidden className="flex h-20 items-center justify-center rounded-sm border border-dashed border-edge text-meta text-muted">
        Giai đoạn 2
      </span>
    );
  }
  const palette = theme.palettes.light!;
  const main = theme.accent === "user" ? accent : theme.accent;
  const header = theme.header === "band" ? palette.header : palette.surface;
  const texture = theme.overlay.texture ? `url("${theme.overlay.texture}")` : undefined;
  return (
    <span aria-hidden className="block h-20 overflow-hidden border" style={{ backgroundColor: palette.paper, backgroundImage: texture, borderColor: palette.edge, borderRadius: theme.radius.lg }}>
      <span className="block h-4" style={{ backgroundColor: header, borderBottom: `1px solid ${palette.line}` }} />
      <span className="flex items-center gap-3 px-3 pt-1">
        <b style={{ color: palette.solar ?? main, fontFamily: theme.fonts.display, fontSize: 40, lineHeight: "44px" }}>10</b>
        <span className="flex flex-1 flex-col gap-1">
          <span className="h-1 w-full rounded-full" style={{ backgroundColor: palette.ink }} />
          <span className="h-1 w-2/3 rounded-full" style={{ backgroundColor: palette.muted }} />
          <span className="h-2 w-8 rounded-sm" style={{ backgroundColor: theme.header === "band" ? palette.band : main }} />
        </span>
      </span>
    </span>
  );
}

type Props = { value: SkinId; accent: string; onChange: (skin: SkinId) => void };

export function ThemePicker({ value, accent, onChange }: Props) {
  const name = useId();
  return (
    <fieldset className="m-0 grid grid-cols-2 gap-2 border-0 p-0">
      <legend className="sr-only">Theme</legend>
      {Object.values(THEMES).map((theme) => (
        <label
          key={theme.id}
          className={`relative flex min-w-0 flex-col gap-2 rounded-md border p-2 has-focus-visible:outline-2 has-focus-visible:outline-accent ${
            theme.id === value ? "border-accent bg-surface ring-1 ring-accent" : "border-line"
          } ${theme.available ? "cursor-pointer hover:border-edge" : "opacity-70"}`}
        >
          <input type="radio" className="sr-only" name={name} checked={theme.id === value} disabled={!theme.available} onChange={() => onChange(theme.id)} />
          <Preview theme={theme} accent={accent} />
          <span className="flex items-start gap-2">
            <span className="min-w-0 flex-1">
              <span className="block font-semibold">{theme.name}</span>
              <span className="block text-meta text-muted">{theme.description}</span>
            </span>
            {theme.id === value && <Check size={16} className="shrink-0 text-accent" aria-hidden />}
          </span>
        </label>
      ))}
    </fieldset>
  );
}
