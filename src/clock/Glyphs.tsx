import { moonPath } from "./geometry";

/** Hào vẽ từ dưới lên; chấm bên phải đánh dấu hào động. */
export function HexagramLines({ lines, movingLine }: { lines: boolean[]; movingLine: number }) {
  return (
    <svg width="34" height="30" viewBox="0 0 34 30" role="img" aria-label={`Hào động ${movingLine}`} className="shrink-0 fill-(--clock-accent)">
      {lines.map((isYang, index) => {
        const y = 26 - index * 5;
        return (
          <g key={index} data-yao={isYang ? "yang" : "yin"}>
            {isYang ? (
              <rect y={y} width="26" height="3" />
            ) : (
              <>
                <rect y={y} width="11" height="3" />
                <rect x="15" y={y} width="11" height="3" />
              </>
            )}
            {index + 1 === movingLine && <circle cx="31" cy={y + 1.5} r="2" />}
          </g>
        );
      })}
    </svg>
  );
}

export function Moon({ age, x, y, radius }: { age: number; x: number; y: number; radius: number }) {
  return (
    <g fill="var(--clock-ink)">
      <circle cx={x} cy={y} r={radius} fill="none" stroke="var(--clock-ink)" strokeWidth={1} opacity={0.5} />
      <path d={moonPath(age, x, y, radius)} />
    </g>
  );
}
