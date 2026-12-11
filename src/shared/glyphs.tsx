/**
 * Biểu tượng trên điều khiển mà theme được phép thay (`ThemeDefinition.glyphs`).
 * Theme không khai thì dùng Lucide.
 */
import { Bell, BellRing, Settings2 } from "lucide-react";
import type { ThemeDefinition } from "./themes";
import { DharmaWheel, TempleBell } from "./zen/icons";

type Glyph = { set?: ThemeDefinition["glyphs"]; size: number; className?: string };

export function BellGlyph({ set, ringing, size, className }: Glyph & { ringing?: boolean }) {
  if (set === "zen") return <TempleBell size={size} strokeWidth={1.5} className={className} />;
  const Icon = ringing ? BellRing : Bell;
  return <Icon size={size} className={className} aria-hidden />;
}

export function SettingsGlyph({ set, size, className }: Glyph) {
  if (set === "zen") return <DharmaWheel size={size} strokeWidth={1.5} className={className} />;
  return <Settings2 size={size} className={className} aria-hidden />;
}
