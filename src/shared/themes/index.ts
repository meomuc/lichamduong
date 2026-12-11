import { bloc } from "./bloc";
import { inkwash } from "./inkwash";
import { modern } from "./modern";
import { taoist } from "./taoist";
import { vajrayana } from "./vajrayana";
import { yinyang } from "./yinyang";
import { zen } from "./zen";
import type { Mode, Overlay, SkinId, ThemeDefinition } from "./types";

export type * from "./types";

/** Thêm theme: đăng ký ở đây, trong `SKINS` (`config.rs`) và `SKIN_NAMES` (`menu.rs`). */
export const THEMES: Record<SkinId, ThemeDefinition> = {
  modern,
  bloc,
  inkwash,
  taoist,
  vajrayana,
  yinyang,
  zen,
};

export const overlayOf = (theme: ThemeDefinition, mode: Mode): Overlay => theme.variants?.[mode]?.overlay ?? theme.overlay;

export const ruleOf = (theme: ThemeDefinition, mode: Mode): ThemeDefinition["rule"] => (theme.variants?.[mode] ? theme.variants[mode].rule : theme.rule);

/** Id lạ thì về mặc định. */
export function getTheme(id: string): ThemeDefinition {
  return Object.hasOwn(THEMES, id) ? THEMES[id as SkinId] : modern;
}
