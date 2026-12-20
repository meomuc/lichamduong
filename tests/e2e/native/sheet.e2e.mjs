// Tờ lịch native: mở ra đúng ngày hôm nay, lùi rồi tiến từng ngày. Tính theo ngày hiện tại.
import { addDays, check, dayLabel } from "./common.mjs";

const stamp = (offset) => dayLabel(addDays(new Date(), offset));

export default function sheet(ui) {
  const shows = (offset) => ui.label(stamp(offset))?.includes("âm lịch") === true;
  check("Tờ lịch mở ở hôm nay", shows(0), stamp(0));
  check("có nút Ngày trước và Ngày sau", ui.has("Ngày trước") && ui.has("Ngày sau"));
  ui.invoke("Ngày trước");
  check("lùi một ngày", shows(-1), stamp(-1));
  ui.invoke("Ngày sau");
  ui.invoke("Ngày sau");
  check("tiến hai ngày tới ngày mai", shows(1), stamp(1));
}
