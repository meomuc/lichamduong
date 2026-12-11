import { CopyCheck, FileText, RotateCw } from "lucide-react";
import type { Config, ConfigView, Layer, ObservanceGroup, Shown, WidgetConfig, WidgetKey } from "../shared/types";
import { tokens, type Theme } from "../shared/theme";
import { getTheme } from "../shared/themes";
import { BirthDateRow } from "./BirthDateRow";
import { ThemePicker } from "./ThemePicker";
import { ColorSetting, HexInput, Swatches } from "./colors";
import { Group, Row, Segmented, Slider, Toggle } from "./controls";
import type { Patch } from "./latest";

export const WIDGET_NAMES: { value: WidgetKey; label: string }[] = [
  { value: "calendar", label: "Lịch tổng quan" },
  { value: "tearoff", label: "Tờ lịch" },
  { value: "reminder", label: "Nhắc nhở" },
  { value: "clock", label: "Đồng hồ" },
];

const LAYERS: { value: Layer; label: string }[] = [
  { value: "desktop", label: "Gắn desktop" },
  { value: "normal", label: "Bình thường" },
  { value: "top", label: "Trên cùng" },
];

const LAYER_HINTS: Record<Layer, string> = {
  desktop: "Nằm dưới mọi cửa sổ và vẫn hiện khi nhấn Win+D.",
  normal: "Xếp lớp như một cửa sổ thông thường.",
  top: "Luôn nổi trên các cửa sổ khác.",
};

const THEMES: { value: Theme; label: string }[] = [
  { value: "light", label: "Sáng" },
  { value: "dark", label: "Tối" },
  { value: "glass", label: "Trong mờ" },
];

const BACKGROUNDS = [
  { value: "#fce7f3", label: "Hồng phấn" },
  { value: "#fef3c7", label: "Vàng kem" },
  { value: "#dcfce7", label: "Xanh bạc hà" },
  { value: "#dbeafe", label: "Xanh da trời" },
  { value: "#172554", label: "Xanh đêm" },
  { value: "#1f2937", label: "Than chì" },
];

const TEXT_COLORS = [
  { value: "#0f172a", label: "Đen mực" },
  { value: "#ffffff", label: "Trắng" },
  { value: "#1e3a8a", label: "Xanh chàm" },
  { value: "#78350f", label: "Nâu" },
];

const OBSERVANCE_TOGGLES: { group: ObservanceGroup; place: keyof Shown; label: string; hint?: string }[] = [
  { group: "traditional", place: "sheet", label: "Ngày truyền thống trên Tờ lịch", hint: "Lễ theo âm lịch: Tết, Rằm, Giỗ Tổ…" },
  { group: "traditional", place: "list", label: "Ngày truyền thống trong Nhắc nhở", hint: "Thành một tab riêng, không đổ chuông." },
  { group: "modern", place: "sheet", label: "Ngày kỷ niệm trên Tờ lịch", hint: "Ngày theo dương lịch: Quốc khánh, Nhà giáo…" },
  { group: "modern", place: "list", label: "Ngày kỷ niệm trong Nhắc nhở", hint: "Thành một tab riêng, không đổ chuông." },
];

/** Những gì theme Đơn giản hạn chế, để người dùng không tưởng widget bị mất. */
const SIMPLE_NOTE =
  "Theme Đơn giản chỉ mở Lịch tổng quan và Tờ lịch để tốn ít máy nhất. Đồng hồ và Nhắc nhở được tắt khi chuyển sang theme này; bật lại trong Cài đặt hoặc menu khay. Nhắc nhở đã đặt vẫn đổ chuông khi widget tắt.";

type Change = (patch: Patch) => void;

type GeneralProps = {
  view: ConfigView;
  change: Change;
  onAutostart: (enabled: boolean) => void;
  onOpenFile: () => void;
  onReload: () => void;
};

export function GeneralPanel({ view, change, onAutostart, onOpenFile, onReload }: GeneralProps) {
  const { general } = view.config;
  return (
    <>
      <Group title="Hệ thống">
        <Toggle label="Khởi động cùng Windows" checked={view.autostart} onChange={onAutostart} />
      </Group>
      <Group title="Xem ngày theo tuổi">
        <BirthDateRow value={general.birthDate} onChange={(birthDate) => change({ general: { birthDate } })} />
      </Group>
      <Group title="Ngày lễ và kỷ niệm">
        {OBSERVANCE_TOGGLES.map(({ group, place, label, hint }) => (
          <Toggle key={`${group}-${place}`} label={label} hint={hint} checked={general.observances[group][place]} onChange={(on) => change({ general: { observances: { [group]: { [place]: on } } } })} />
        ))}
      </Group>
      <Group title="Nhắc nhở">
        <Toggle
          label="Bắt buộc tắt khi đến giờ nhắc"
          hint={general.blockingAlarm ? "Phủ mọi màn hình cho tới khi bấm Tắt hoặc Nhắc lại." : "Chỉ hiện thông báo Windows rồi tự ẩn."}
          checked={general.blockingAlarm}
          onChange={(blockingAlarm) => change({ general: { blockingAlarm } })}
        />
      </Group>
      <Group title="Căn chỉnh">
        <Toggle label="Hít vào mép" hint="Thả widget gần mép màn hình hoặc widget khác để tự căn thẳng." checked={general.snap} onChange={(snap) => change({ general: { snap } })} />
        {general.snap && (
          <Slider label="Khoảng hút" value={general.snapDistance} min={4} max={48} unit="px" onChange={(snapDistance) => change({ general: { snapDistance } })} />
        )}
      </Group>
      <Group title="File cấu hình">
        <div className="px-3 py-2">
          <p className="m-0 break-all text-meta text-muted select-text">{view.path}</p>
          <p className="m-0 mt-1">Sửa file bằng trình soạn thảo, lưu lại rồi nhấn Nạp lại.</p>
          <div className="mt-2 flex flex-wrap gap-2">
            <button type="button" className="btn" onClick={onOpenFile}>
              <FileText size={14} aria-hidden /> Mở file cấu hình
            </button>
            <button type="button" className="btn" onClick={onReload}>
              <RotateCw size={14} aria-hidden /> Nạp lại
            </button>
          </div>
        </div>
      </Group>
    </>
  );
}

type WidgetProps = { config: Config; selected: WidgetKey; onSelect: (key: WidgetKey) => void; change: Change };

export function WidgetPanel({ config, selected, onSelect, change }: WidgetProps) {
  const widget = config.widgets[selected];
  // Đồng hồ có kích thước cố định và bộ màu riêng theo mặt đồng hồ.
  const isClock = selected === "clock";
  const set = (patch: Partial<WidgetConfig>) => change({ widgets: { [selected]: patch } });
  const { fontScale, textColor, background } = widget;
  const { theme, accent, skin } = config.appearance;
  const adjusted = textColor !== null && tokens(theme, accent, { background, textColor }, skin)["--color-ink"] !== textColor;
  const applyToAll = () => {
    const look = { fontScale, textColor, background };
    change({ widgets: { calendar: look, tearoff: look, reminder: look } });
  };
  return (
    <>
      <div className="mb-4">
        <Segmented label="Chọn widget" value={selected} options={WIDGET_NAMES} onChange={onSelect} />
      </div>
      <Group title="Cửa sổ">
        <Toggle label="Hiển thị" checked={widget.visible} onChange={(visible) => set({ visible })} />
        <Row label="Lớp hiển thị" hint={LAYER_HINTS[widget.layer]}>
          <Segmented label="Lớp hiển thị" value={widget.layer} options={LAYERS} onChange={(layer) => set({ layer })} />
        </Row>
        <Toggle label="Khóa vị trí" hint="Không kéo hay đổi cỡ được." checked={widget.locked} onChange={(locked) => set({ locked })} />
        <Toggle
          label="Bấm xuyên"
          hint="Chuột đi xuyên qua widget. Giữ Alt để thao tác; có thể tắt từ menu khay."
          checked={widget.clickThrough}
          onChange={(clickThrough) => set({ clickThrough })}
        />
      </Group>
      <Group title="Hiển thị">
        <Slider label="Độ đậm" hint="Càng thấp càng trong suốt." value={widget.opacity} min={10} max={100} step={5} unit="%" onChange={(opacity) => set({ opacity })} />
        <Toggle label="Rõ lên khi di chuột vào" checked={widget.hoverOpacity !== null} onChange={(on) => set({ hoverOpacity: on ? 100 : null })} />
        {widget.hoverOpacity !== null && (
          <Slider label="Độ đậm khi di chuột" value={widget.hoverOpacity} min={10} max={100} step={5} unit="%" onChange={(hoverOpacity) => set({ hoverOpacity })} />
        )}
        <Slider label="Kích thước" hint="Phóng to hay thu nhỏ toàn bộ widget." value={widget.scale} min={75} max={150} step={5} unit="%" onChange={(scale) => set({ scale })} />
      </Group>
      {isClock && (
        <Group title="Mặt đồng hồ">
          <Toggle
            label="Thông tin phong thủy"
            hint="Bảng canh giờ, quẻ và âm lịch dưới mặt đồng hồ."
            checked={config.clock.showInfo}
            onChange={(showInfo) => change({ clock: { showInfo } })}
          />
        </Group>
      )}
      {!isClock && (
        <>
          <Group title="Chiều cao">
            <Toggle
              label="Chiều cao theo nội dung"
              hint={widget.autoHeight ? "Chỉ kéo được bề ngang; nội dung dài quá màn hình thì cuộn." : "Kéo mép widget để đổi cả cao lẫn rộng."}
              checked={widget.autoHeight}
              onChange={(autoHeight) => set({ autoHeight })}
            />
          </Group>
          <Group title="Chữ và nền">
            <Slider label="Cỡ chữ" hint="Chỉ đổi chữ, giữ nguyên khung." value={fontScale} min={85} max={130} step={5} unit="%" onChange={(value) => set({ fontScale: value })} />
            <ColorSetting
              label="Màu chữ"
              hint={adjusted ? "Màu này khó đọc trên nền hiện tại nên widget đã tự chỉnh đậm nhạt." : undefined}
              value={textColor}
              options={TEXT_COLORS}
              onChange={(value) => set({ textColor: value })}
            />
            <ColorSetting label="Màu nền" value={background} options={BACKGROUNDS} onChange={(value) => set({ background: value })} />
            <div className="flex justify-end px-3 py-2">
              <button type="button" className="btn" onClick={applyToAll}>
                <CopyCheck size={14} aria-hidden /> Áp cho ba widget lịch
              </button>
            </div>
          </Group>
        </>
      )}
    </>
  );
}

export function AppearancePanel({ config, change }: { config: Config; change: Change }) {
  const { theme, accent, skin } = config.appearance;
  const set = (patch: Partial<Config["appearance"]>) => change({ appearance: patch });
  const definition = getTheme(skin);
  const modes = THEMES.filter((mode) => definition.modes.includes(mode.value)).map((mode) => ({ ...mode, label: definition.modeNames?.[mode.value] ?? mode.label }));
  const mode = definition.modes.includes(theme) ? theme : definition.modes[0];
  const swatches = definition.accents.map((a) => ({ value: a.light, label: a.name, color: mode === "dark" ? a.dark : a.light }));
  return (
    <>
      <section className="mb-4">
        <h2 className="m-0 mb-1 text-body font-semibold">Theme</h2>
        <ThemePicker appearance={config.appearance} onChange={(value) => set({ skin: value })} />
        <p className="m-0 mt-1 text-meta text-muted">Đổi theme không làm dời widget. Cũng chọn được bằng chuột phải trên widget.</p>
        {definition.id === "modern" && <p role="note" className="m-0 mt-2 rounded-md border border-line bg-surface p-2 text-meta">{SIMPLE_NOTE}</p>}
      </section>
      <Group title="Chế độ màu">
        <Row label="Giao diện" hint="Áp cho các widget, đồng hồ theo theme và cửa sổ này.">
          <Segmented label="Chế độ màu" value={mode} options={modes} onChange={(value) => set({ theme: value })} />
        </Row>
      </Group>
      <Group title="Màu nhấn">
        <Row label="Màu có sẵn" hint="Dùng cho ngày đang chọn, nút chính và công tắc.">
          <Swatches options={swatches} value={accent} onPick={(value) => set({ accent: value })} />
        </Row>
        <Row label="Mã màu riêng" hint="Dạng #rrggbb. Màu khó đọc sẽ được tự chỉnh đậm nhạt." htmlFor="accent-hex">
          <HexInput id="accent-hex" value={accent} onCommit={(value) => set({ accent: value })} />
        </Row>
      </Group>
    </>
  );
}
