// Vị trí, kéo và Hít mép: mở đúng chỗ đã lưu; kéo sát góc màn hình thì hít mép rồi ghi lại.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { check, sleep } from "./common.mjs";

export default async function layout(ui, app) {
  const saved = () => JSON.parse(readFileSync(join(app.data, "settings.json"), "utf8")).widgets.tearoff;
  const before = ui.rect();
  check("mở đúng chỗ đã lưu", before.x === 300 && before.y === 200, `${before.x},${before.y}`);

  // Thanh tiêu đề cách mép cửa sổ một viền trong suốt cộng nửa chiều cao thanh (tỉ lệ theo cỡ cửa sổ).
  const unit = before.w / 356;
  const grab = { x: Math.round(before.x + before.w / 2), y: Math.round(before.y + 28 * unit) };
  // Thả cách góc trên trái vài pixel: trong khoảng hút.
  // Chuột thật đôi lúc chưa tới kịp cửa sổ lúc nhấn (cửa sổ chưa dựng xong): cửa sổ đứng nguyên thì kéo lại.
  let after = before;
  for (let attempt = 0; attempt < 3 && after.x === before.x && after.y === before.y; attempt++) {
    ui.drag(grab.x, grab.y, -(before.x - 4), -(before.y - 5));
    await sleep(1800);
    after = ui.rect();
  }
  check("kéo sát góc thì Hít mép về góc", after.x === 0 && after.y === 0, `${after.x},${after.y}`);
  const widget = saved();
  check("chỗ mới được ghi vào settings.json", widget.x === 0 && widget.y === 0, `${widget.x},${widget.y}`);
}
