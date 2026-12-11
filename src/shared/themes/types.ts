/** Chế độ màu (độc lập với theme). */
export type Mode = "light" | "dark" | "glass";

export type SkinId = "modern" | "bloc" | "inkwash" | "taoist" | "vajrayana" | "yinyang" | "zen";

/** Màu của một theme ở một chế độ; mỗi khóa thành biến `--color-<khóa>`. */
export type Palette = {
  paper: string;
  surface: string;
  line: string;
  edge: string;
  field: string;
  ink: string;
  muted: string;
  gold: string;
  red: string;
  green: string;
  /** Dải trang trí và chữ trên dải. */
  band: string;
  "on-band": string;
  /** Thanh tiêu đề widget và chữ trên đó. */
  header: string;
  "on-header": string;
  /** Số ngày dương lớn của ngày thường; bỏ trống thì dùng màu nhấn. */
  solar?: string;
  /** Màu nền ô trang trí thứ hai, đi với chữ `on-band`. */
  jade?: string;
  /** Màu nét trang trí, không dùng cho chữ. */
  trim?: string;
};

/** Một màu nhấn với sắc cho nền sáng và nền tối; `light` cũng là giá trị được lưu. */
export type Accent = { name: string; light: string; dark: string };

/** Lớp nền họa tiết nằm dưới nội dung widget. */
export type Overlay = {
  /** Ảnh lặp làm vân giấy (URL hoặc data URI). */
  texture?: string;
  /** Hình chìm phủ cả thẻ; `ink` là màu nét đậm nhất, dùng để kiểm tương phản. */
  watermark?: { image: string; ink: string; opacity: number; position?: string; size?: string };
  /** Khung trang trí chia 9 ô, mỗi ô góc 16px, vẽ đè lên mép thẻ. */
  frame?: string;
};

/** Phông riêng đi kèm theme. */
export type FontFaceSource = { family: string; url: string; weight?: string };

export type Fonts = {
  sans: string;
  serif: string;
  /** Số ngày lớn. */
  display: string;
  /** Chữ trên dải tiêu đề. */
  condensed: string;
  faces?: FontFaceSource[];
};

/** Tên hình của các dấu trên lịch; hình vẽ ở `src/shared/marks.tsx`. */
export type MarkSet = {
  selected: "circle" | "pencil" | "brush" | "octagon" | "lotus" | "halves" | "enso";
  today: "dashed" | "underline" | "dot" | "dashed-octagon" | "beads" | "corners" | "bud";
  /** Ngày tốt; hạng cao nhất vẽ đặc. */
  good: "star" | "flower" | "plum" | "diamond" | "norbu" | "yang" | "lotus";
  bad: "cross" | "slash" | "stroke" | "yao" | "dagger" | "opposed" | "ripple";
  reminder: "dot" | "flag" | "drop" | "bead" | "triad" | "taiji" | "bell";
  /** Ô tích hoàn thành nhắc nhở. */
  check: "square" | "tick" | "brush" | "diamond" | "lotus" | "halves" | "enso";
  /** Nút thêm nhắc nhở. */
  add: "outline" | "stamp" | "seal" | "double" | "jewel" | "disc" | "ring";
  /** Dấu trước tiêu đề mục, kiêm dấu thu gọn. */
  section: "chevron" | "tab" | "seal" | "trigram" | "vajra" | "taiji" | "wheel";
};

export type ThemeDefinition = {
  marks: MarkSet;
  /** Bộ biểu tượng riêng cho chuông và nút cài đặt; bỏ trống thì dùng Lucide. */
  glyphs?: "zen";
  id: SkinId;
  name: string;
  description: string;
  /** Chế độ màu hỗ trợ, cái đầu là mặc định. */
  modes: Mode[];
  palettes: Partial<Record<Mode, Palette>>;
  /** Màu nhấn gợi ý, cái đầu là mặc định (khớp `default_look` trong `config.rs`). */
  accents: Accent[];
  /** Tên riêng của chế độ màu; bỏ trống thì dùng "Sáng", "Tối". */
  modeNames?: Partial<Record<Mode, string>>;
  fonts: Fonts;
  radius: { sm: string; md: string; lg: string };
  shadow: string;
  /** `band`: thanh tiêu đề là dải màu, điều khiển trên đó đổi theo. */
  header: "plain" | "band";
  /** Dải sọc nhiều màu ở mép dưới thanh tiêu đề. */
  strip?: string[];
  overlay: Overlay;
  /** Họa tiết và đường chia của một chế độ khi khác bộ chung. */
  variants?: Partial<Record<Mode, { overlay: Overlay; rule?: { color: string; image?: string } }>>;
  /** Đường chia mục riêng: màu và nét vẽ lặp (cao 9px, ba hàng). */
  rule?: { color: string; image?: string };
  /** Đóng ấn cho ngày Rằm, Mùng 1 và ngày bắt đầu tiết khí. */
  seal?: boolean;
  /** Bố cục tờ lịch ngày. */
  sheet: "classic" | "bloc" | "taoist" | "vajrayana" | "yinyang" | "zen";
};
