/** Chữ in trên tờ lịch bloc: tiếng Việt, tiếng Anh và cột chữ Hán. */
import { parts, weekdayIndex, weekdayName } from "../shared/dates";
import type { DayInfo } from "../shared/types";

const CAN = ["Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý"];
const CAN_HAN = "甲乙丙丁戊己庚辛壬癸";
const CHI = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"];
const CHI_HAN = "子丑寅卯辰巳午未申酉戌亥";
const ANIMALS = ["Chuột", "Trâu", "Hổ", "Mèo", "Rồng", "Rắn", "Ngựa", "Dê", "Khỉ", "Gà", "Chó", "Lợn"];
const ANIMALS_HAN = "鼠牛虎貓龍蛇馬羊猴雞狗豬";

const SOLAR_MONTHS = ["Một", "Hai", "Ba", "Tư", "Năm", "Sáu", "Bảy", "Tám", "Chín", "Mười", "Mười Một", "Mười Hai"];
const LUNAR_MONTHS = ["Giêng", "Hai", "Ba", "Tư", "Năm", "Sáu", "Bảy", "Tám", "Chín", "Mười", "Một", "Chạp"];
const LUNAR_MONTHS_HAN = ["正", "二", "三", "四", "五", "六", "七", "八", "九", "十", "十一", "臘"];
const ENGLISH_MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const ENGLISH_WEEKDAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const DIGITS_HAN = "一二三四五六七八九十";
const WEEKDAYS_HAN = "日一二三四五六";

const TERMS_HAN: Record<string, string> = {
  "Xuân Phân": "春分", "Thanh Minh": "清明", "Cốc Vũ": "穀雨", "Lập Hạ": "立夏", "Tiểu Mãn": "小滿", "Mang Chủng": "芒種",
  "Hạ Chí": "夏至", "Tiểu Thử": "小暑", "Đại Thử": "大暑", "Lập Thu": "立秋", "Xử Thử": "處暑", "Bạch Lộ": "白露",
  "Thu Phân": "秋分", "Hàn Lộ": "寒露", "Sương Giáng": "霜降", "Lập Đông": "立冬", "Tiểu Tuyết": "小雪", "Đại Tuyết": "大雪",
  "Đông Chí": "冬至", "Tiểu Hàn": "小寒", "Đại Hàn": "大寒", "Lập Xuân": "立春", "Vũ Thủy": "雨水", "Kinh Trập": "驚蟄",
};

/** Ngày âm viết kiểu lịch cũ: 初一, 十五, 廿三. */
export function hanDay(day: number): string {
  if (day <= 10) return `初${DIGITS_HAN[day - 1]}`;
  if (day < 20) return `十${DIGITS_HAN[day - 11]}`;
  if (day === 20) return "二十";
  return day < 30 ? `廿${DIGITS_HAN[day - 21]}` : "三十";
}

function split(canChi: string): { can: number; chi: number } {
  const [can, chi] = canChi.split(" ");
  return { can: CAN.indexOf(can), chi: CHI.indexOf(chi) };
}

function hanCanChi(canChi: string): string {
  const { can, chi } = split(canChi);
  return `${CAN_HAN.charAt(can)}${CHI_HAN.charAt(chi)}`;
}

export type BlocText = {
  solarMonth: string;
  englishMonth: string;
  weekday: string;
  englishWeekday: string;
  lunarMonth: string;
  /** Can chi của giờ Tý, giờ đầu ngày. */
  hour: string;
  animal: { name: string; han: string };
  han: { yearMonth: string; month: string; day: string; dayHour: string; term: string; weekday: string };
};

export function blocText(info: DayInfo): BlocText {
  const { month } = parts(info.date);
  const weekday = weekdayIndex(info.date);
  const { lunar } = info;
  const isFull = info.lunarMonthDays === 30;
  const { can, chi } = split(info.dayCanChi);
  // Ngũ thử độn: can của giờ Tý suy từ can của ngày.
  const hourCan = (can % 5) * 2;

  return {
    solarMonth: `Tháng ${SOLAR_MONTHS[month - 1]}`,
    englishMonth: ENGLISH_MONTHS[month - 1],
    weekday: weekdayName(info.date),
    englishWeekday: ENGLISH_WEEKDAYS[weekday],
    lunarMonth: `Tháng ${LUNAR_MONTHS[lunar.month - 1]}${lunar.leap ? " nhuận" : ""} (${isFull ? "đủ" : "thiếu"})`,
    hour: `${CAN[hourCan]} Tý`,
    animal: { name: ANIMALS[chi], han: ANIMALS_HAN.charAt(chi) },
    han: {
      yearMonth: `${hanCanChi(info.yearCanChi)}年${lunar.leap ? "閏" : ""}${LUNAR_MONTHS_HAN[lunar.month - 1]}月${isFull ? "大" : "小"}`,
      month: `${hanCanChi(info.monthCanChi)}月`,
      day: hanDay(lunar.day),
      dayHour: `${hanCanChi(info.dayCanChi)}日${CAN_HAN.charAt(hourCan)}子時`,
      term: TERMS_HAN[info.solarTerm] ?? "",
      weekday: `星期${WEEKDAYS_HAN.charAt(weekday)}`,
    },
  };
}
