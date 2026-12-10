import { bloc } from "./bloc";
import { modern } from "./modern";
import type { SkinId, ThemeDefinition } from "./types";

export type * from "./types";

/**
 * Chỗ chờ cho theme chưa làm. Giai đoạn 2: thay bằng file định nghĩa riêng và
 * thêm id vào `SKINS` trong `src-tauri/src/config.rs`.
 */
const upcoming = (id: SkinId, name: string, description: string): ThemeDefinition => ({
  ...modern,
  id,
  name,
  description,
  available: false,
});

export const THEMES: Record<SkinId, ThemeDefinition> = {
  modern,
  bloc,
  inkwash: upcoming("inkwash", "Thủy Mặc", "Tranh mực tàu."),
  taoist: upcoming("taoist", "Đạo Giáo", "Bát quái, phù lục."),
};

/** Theme dùng được; id lạ hoặc chưa làm thì về mặc định. */
export function getTheme(id: string): ThemeDefinition {
  const theme = THEMES[id as SkinId];
  return theme?.available ? theme : modern;
}
