import { useEffect, useState } from "react";
import { ClockFrame } from "./ClockFrame";

export function App() {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const timer = setInterval(() => setNow(new Date()), 1000);
    return () => clearInterval(timer);
  }, []);

  return (
    <ClockFrame>
      {(drag) => (
        <div data-tauri-drag-region={drag} className="grid aspect-square w-full place-items-center rounded-full bg-paper shadow-widget">
          <time data-tauri-drag-region={drag} className="font-serif text-display tabular-nums">
            {now.toLocaleTimeString("vi-VN", { hour: "2-digit", minute: "2-digit" })}
          </time>
        </div>
      )}
    </ClockFrame>
  );
}
