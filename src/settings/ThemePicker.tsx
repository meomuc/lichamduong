import { Check } from "lucide-react";
import { useId } from "react";
import { accentShade } from "../shared/theme";
import { THEMES, getTheme, overlayOf, type SkinId, type ThemeDefinition } from "../shared/themes";
import type { Config } from "../shared/types";

type Look = { theme: Config["appearance"]["theme"]; accent: string };

/** Bản thu nhỏ của widget vẽ bằng chính màu và phông của theme. */
function Preview({ theme, look }: { theme: ThemeDefinition; look: Look }) {
  const mode = theme.modes.includes(look.theme) ? look.theme : theme.modes[0];
  const palette = theme.palettes[mode]!;
  const main = accentShade(theme.id, mode, look.accent);
  const header = theme.header === "band" ? palette.header : palette.surface;
  const overlay = overlayOf(theme, mode);
  const { watermark } = overlay;
  const texture = overlay.texture ? `url("${overlay.texture}")` : undefined;
  return (
    <span aria-hidden className="relative isolate block h-20 overflow-hidden border" style={{ backgroundColor: palette.paper, backgroundImage: texture, borderColor: palette.edge, borderRadius: theme.radius.lg }}>
      {/* Hình chìm đậm gấp đôi thật để nhận ra trên thẻ nhỏ. */}
      {watermark && (
        <span className="absolute inset-0 -z-10" style={{ background: `url("${watermark.image}") ${watermark.position ?? "center"} / ${watermark.size ?? "cover"} no-repeat`, opacity: watermark.opacity * 2 }} />
      )}
      {overlay.frame && <span className="absolute inset-0 border-[16px] border-transparent" style={{ borderImage: `url("${overlay.frame}") 16 stretch` }} />}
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

type Props = { appearance: Config["appearance"]; onChange: (skin: SkinId) => void };

export function ThemePicker({ appearance, onChange }: Props) {
  const name = useId();
  const value = getTheme(appearance.skin).id;
  // Mỗi thẻ vẽ đúng vẻ sẽ hiện khi chọn nó.
  const lookOf = (theme: ThemeDefinition): Look =>
    theme.id === value ? appearance : (appearance.looks[theme.id] ?? { theme: theme.modes[0], accent: theme.accents[0].light });
  return (
    <fieldset className="m-0 grid grid-cols-2 gap-2 border-0 p-0">
      <legend className="sr-only">Theme</legend>
      {Object.values(THEMES).map((theme) => (
        <label
          key={theme.id}
          className={`relative flex min-w-0 flex-col gap-2 rounded-md border p-2 has-focus-visible:outline-2 has-focus-visible:outline-accent ${
            theme.id === value ? "border-accent bg-surface ring-1 ring-accent" : "border-line"
          } cursor-pointer hover:border-edge`}
        >
          <input type="radio" className="sr-only" name={name} checked={theme.id === value} onChange={() => onChange(theme.id)} />
          <Preview theme={theme} look={lookOf(theme)} />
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
