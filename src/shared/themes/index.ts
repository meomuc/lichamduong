import { bloc } from "./bloc";
import { inkwash } from "./inkwash";
import { modern } from "./modern";
import { taoist } from "./taoist";
import type { SkinId, ThemeDefinition } from "./types";

export type * from "./types";

/** Thêm theme: đăng ký ở đây, trong `SKINS` (`config.rs`) và `SKIN_NAMES` (`menu.rs`). */
export const THEMES: Record<SkinId, ThemeDefinition> = {
  modern,
  bloc,
  inkwash,
  taoist,
};

/** Id lạ thì về mặc định. */
export function getTheme(id: string): ThemeDefinition {
  return Object.hasOwn(THEMES, id) ? THEMES[id as SkinId] : modern;
}
