/** Bản màu khác của một hình SVG (nhập bằng `?raw`), để mỗi chế độ khỏi cần một file. */
export const recolor = (svg: string, from: string, to: string): string => `data:image/svg+xml,${encodeURIComponent(svg.replaceAll(from, to))}`;
