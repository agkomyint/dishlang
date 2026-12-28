import { TASTE } from "@/lib/data";

export default function TasteBars() {
  return (
    <div className="taste">
      {TASTE.map((row, i) => (
        <div className="taste-row" key={row.name}>
          <span className="taste-name">{row.name}</span>
          <span className="taste-track">
            <span
              className="taste-fill"
              style={{
                width: `${Math.max(row.value * 100, 0.6)}%`,
                animationDelay: `${i * 55}ms`,
              }}
            />
          </span>
          <span className="taste-val">{row.value.toFixed(2)}</span>
        </div>
      ))}
    </div>
  );
}
