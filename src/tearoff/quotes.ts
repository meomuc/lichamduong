import { isoOf, parts } from "../shared/dates";

/** Tục ngữ, ca dao Việt Nam (thuộc phạm vi công cộng). */
const QUOTES = [
  "Có công mài sắt, có ngày nên kim.",
  "Một cây làm chẳng nên non, ba cây chụm lại nên hòn núi cao.",
  "Ăn quả nhớ kẻ trồng cây.",
  "Uống nước nhớ nguồn.",
  "Đi một ngày đàng, học một sàng khôn.",
  "Thất bại là mẹ thành công.",
  "Lời nói chẳng mất tiền mua, lựa lời mà nói cho vừa lòng nhau.",
  "Lá lành đùm lá rách.",
  "Không thầy đố mày làm nên.",
  "Học thầy không tày học bạn.",
  "Kiến tha lâu cũng đầy tổ.",
  "Giấy rách phải giữ lấy lề.",
  "Đói cho sạch, rách cho thơm.",
  "Gần mực thì đen, gần đèn thì rạng.",
  "Thuận vợ thuận chồng, tát bể Đông cũng cạn.",
  "Chớ thấy sóng cả mà ngã tay chèo.",
  "Tốt gỗ hơn tốt nước sơn.",
  "Một điều nhịn là chín điều lành.",
  "Nhiễu điều phủ lấy giá gương, người trong một nước phải thương nhau cùng.",
  "Công cha như núi Thái Sơn, nghĩa mẹ như nước trong nguồn chảy ra.",
  "Bầu ơi thương lấy bí cùng, tuy rằng khác giống nhưng chung một giàn.",
  "Muốn biết phải hỏi, muốn giỏi phải học.",
  "Nước chảy đá mòn.",
  "Có chí thì nên.",
  "Việc hôm nay chớ để ngày mai.",
  "Ăn có nhai, nói có nghĩ.",
  "Một giọt máu đào hơn ao nước lã.",
  "Cái nết đánh chết cái đẹp.",
  "Chị ngã em nâng.",
  "Năng nhặt chặt bị.",
  "Tấc đất tấc vàng.",
];

export function quoteFor(iso: string): string {
  const { year, month, day } = parts(iso);
  const dayOfYear = Math.round((Date.parse(isoOf(year, month, day)) - Date.parse(isoOf(year, 1, 1))) / 86_400_000);
  return QUOTES[(dayOfYear + year) % QUOTES.length];
}
