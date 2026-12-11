import type { Theme } from "./theme";
import type { SkinId } from "./themes";

/** Kiểu dữ liệu trả về từ backend Rust. */
export type WidgetKey = "calendar" | "tearoff" | "reminder" | "clock";
export type ClockFace = "theme" | "ink" | "elements" | "bagua" | "luopan" | "mandala" | "zodiac" | "dharma";
export type BaguaOrder = "early" | "later";
export type ClockSettings = { face: ClockFace; secondHand: boolean; bagua: BaguaOrder; showInfo: boolean };
export type Layer = "desktop" | "normal" | "top";

export type WidgetConfig = {
  visible: boolean;
  layer: Layer;
  locked: boolean;
  clickThrough: boolean;
  opacity: number;
  hoverOpacity: number | null;
  scale: number;
  fontScale: number;
  textColor: string | null;
  background: string | null;
  autoHeight: boolean;
};

export type Config = {
  general: { snap: boolean; snapDistance: number; blockingAlarm: boolean; birthDate: string | null; observances: Record<ObservanceGroup, Shown> };
  appearance: { theme: Theme; accent: string; skin: SkinId; looks: Partial<Record<SkinId, { theme: Theme; accent: string }>> };
  widgets: Record<WidgetKey, WidgetConfig>;
  clock: ClockSettings;
};

export type ConfigView = { config: Config; error: string | null; autostart: boolean; path: string };

export type LunarDate = { day: number; month: number; year: number; leap: boolean };

export type DayInfo = {
  date: string;
  lunar: LunarDate;
  /** 30 là tháng đủ, 29 là tháng thiếu. */
  lunarMonthDays: number;
  dayCanChi: string;
  monthCanChi: string;
  yearCanChi: string;
  solarTerm: string;
  startsSolarTerm: boolean;
  luckyHours: string[];
  holiday: string | null;
  /** Ngày lễ và kỷ niệm của ngày này, ngày nghỉ đứng trước. */
  observances: Observance[];
};

export type ObservanceGroup = "traditional" | "modern";
export type Observance = { id: string; group: ObservanceGroup; name: string; short: string; description: string; dayOff: boolean };
/** Lần tới của một ngày lễ. */
export type UpcomingObservance = Observance & { date: string; lunar: LunarDate };
/** Hiện một nhóm ngày lễ ở đâu. */
export type Shown = { sheet: boolean; list: boolean };

export type Selection = { revision: number; today: string; info: DayInfo };

export type CalendarDay = { date: string; lunar: LunarDate; holiday: string | null; termStart: string | null; hasReminder: boolean };

export type Activity = { name: string; score: number };
export type Star = { name: string; note: string };

export type DayDetail = {
  date: string;
  lunarDate: string;
  dayCanChi: string;
  monthCanChi: string;
  yearCanChi: string;
  dayKind: string;
  score: number | null;
  verdict: string;
  luckyHours: string;
  activities: Activity[];
  shouldDo: string[];
  limit: string[];
  avoid: string[];
  duty: string;
  dutyNote: string;
  napAm: string;
  season: string;
  solarTerm: string;
  mansion: string;
  mansionElement: string;
  mansionAnimal: string;
  wealthDirection: string;
  loveDirection: string;
  badDirection: string;
  dayConflicts: string;
  monthConflicts: string;
  goodStars: Star[];
  badStars: Star[];
};

export type DetailEvent = { revision: number; date: string; detail: DayDetail | null; error: string | null };

export type Repeat = "none" | "daily" | "weekly" | "solarMonthly" | "lunarMonthly" | "solarYearly" | "lunarYearly";

export type ReminderInput = { title: string; date: string; time: string; repeat: Repeat; note: string; warnings: number[] };

/** Một lần hẹn: `date` là ngày mốc, `occurs` là ngày của lần này. */
export type ReminderItem = ReminderInput & { id: string; done: boolean; occurs: string };

export type Agenda = { today: ReminderItem[]; upcoming: ReminderItem[] };

export type Element = "wood" | "fire" | "earth" | "metal" | "water";

export type ClockInfo = {
  lunar: LunarDate;
  yearCanChi: string;
  dayCanChi: string;
  dayNapAm: string;
  dayElement: Element;
  /** `branch`: 0 = Tý … 11 = Hợi. */
  hour: { canChi: string; branch: number; lucky: boolean; element: Element };
  solarTerm: string;
  /** 0 = Xuân Phân, mỗi tiết 15° hoàng kinh. */
  termIndex: number;
  sunDegrees: number;
  moon: { age: number; name: string };
  /** `lines` từ hào 1 (dưới cùng) tới hào 6, `true` là hào dương. */
  hexagram: { number: number; name: string; meaning: string; lines: boolean[]; movingLine: number };
  refreshInSeconds: number;
};
