import { getVersion } from "@tauri-apps/api/app";
import { Coffee } from "lucide-react";
import { useEffect, useState } from "react";
import icon from "../../src-tauri/icons/128x128.png";
import qr from "../assets/donate-qr.png";
import { Group, Row } from "./controls";

type AboutProps = { coffee: boolean; onCoffee: (open: boolean) => void };

export function AboutPanel({ coffee, onCoffee }: AboutProps) {
  const [version, setVersion] = useState("");
  useEffect(() => {
    getVersion().then(setVersion, () => setVersion(""));
  }, []);

  return (
    <>
      <div className="mb-4 flex items-center gap-4">
        <img src={icon} alt="" width={64} height={64} className="shrink-0" />
        <div>
          <p className="m-0 font-serif text-day font-bold">Lịch Âm Dương</p>
          <p className="m-0 text-muted">{version && `Phiên bản ${version} · `}Tác giả: Anh Tiên Sinh</p>
        </div>
      </div>

      <Group title="Ủng hộ tác giả">
        <Row label="Phần mềm miễn phí" hint="Mọi tính năng dùng được ngay, không quảng cáo. Nếu thấy hữu ích, bạn có thể mời tác giả một ly cà phê.">
          <button
            type="button"
            aria-expanded={coffee}
            aria-controls="coffee-qr"
            onClick={() => onCoffee(!coffee)}
            className="flex h-8 items-center gap-2 rounded-md bg-accent px-3 font-semibold text-on-accent"
          >
            <Coffee size={16} aria-hidden /> Mời tác giả ly cà phê
          </button>
        </Row>
        {coffee && (
          <figure id="coffee-qr" className="m-0 flex flex-col items-center gap-2 px-3 py-4">
            <img src={qr} alt="Mã QR để mời tác giả ly cà phê" width={224} className="rounded-md" />
            <figcaption className="text-meta text-muted">Quét mã bằng điện thoại, kiểm tra tên người nhận trước khi chuyển.</figcaption>
          </figure>
        )}
      </Group>

      <Group title="Dữ liệu và quyền riêng tư">
        <Row label="Nguồn dữ liệu xem ngày" hint="Nội dung ngày tốt xấu lấy từ xemngay.com, chỉ để tham khảo. Âm lịch tính theo thuật toán của Hồ Ngọc Đức.">
          <span className="text-muted">xemngay.com</span>
        </Row>
        <Row
          label="Thông tin của bạn"
          hint="Nhắc nhở và cài đặt lưu trên máy này. Chỉ khi dùng “Xem ngày theo tuổi”, ngày sinh bạn nhập được gửi tới xemngay.com để lọc ngày."
        >
          <span className="text-muted">Lưu trên máy</span>
        </Row>
      </Group>
    </>
  );
}
