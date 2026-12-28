"use client";

import { useState } from "react";
import { SERIES } from "@/lib/data";

const W = 760;
const H = 300;
const PAD = { l: 46, r: 18, t: 20, b: 38 };
const TMAX = 360;
const YMAX = 200;

const x = (t: number) => PAD.l + (t / TMAX) * (W - PAD.l - PAD.r);
const y = (v: number) => PAD.t + (1 - v / YMAX) * (H - PAD.t - PAD.b);

function pathFor(vals: number[]) {
  return vals
    .map(
      (v, i) =>
        `${i === 0 ? "M" : "L"}${x(SERIES.time[i]).toFixed(1)},${y(v).toFixed(1)}`,
    )
    .join(" ");
}

const YTICKS = [0, 50, 100, 140, 200];
const XTICKS = [0, 60, 120, 180, 240, 300, 360];

export default function TempChart() {
  const [hover, setHover] = useState<number | null>(null);

  function onMove(e: React.MouseEvent<SVGSVGElement>) {
    const rect = e.currentTarget.getBoundingClientRect();
    const vx = ((e.clientX - rect.left) / rect.width) * W;
    let best = 0;
    let bestD = Infinity;
    SERIES.time.forEach((t, i) => {
      const d = Math.abs(x(t) - vx);
      if (d < bestD) {
        bestD = d;
        best = i;
      }
    });
    setHover(best);
  }

  const h = hover !== null ? hover : null;

  return (
    <div className="chart-frame">
      <svg
        viewBox={`0 0 ${W} ${H}`}
        width="100%"
        role="img"
        aria-label="Pan, surface and core temperature of a 250 g steak over 340 seconds"
        onMouseMove={onMove}
        onMouseLeave={() => setHover(null)}
        style={{ display: "block", touchAction: "pan-y" }}
      >
        {/* horizontal grid */}
        {YTICKS.map((t) => (
          <g key={t}>
            <line
              x1={PAD.l}
              x2={W - PAD.r}
              y1={y(t)}
              y2={y(t)}
              stroke={t === 140 ? "var(--line-2)" : "var(--line)"}
              strokeWidth="1"
              strokeDasharray={t === 140 ? "4 4" : undefined}
            />
            <text
              x={PAD.l - 10}
              y={y(t) + 3.5}
              textAnchor="end"
              fontSize="9.5"
              fontFamily="var(--mono)"
              fill="var(--faint)"
            >
              {t}
            </text>
          </g>
        ))}

        {/* maillard label */}
        <text
          x={W - PAD.r}
          y={y(140) - 6}
          textAnchor="end"
          fontSize="9"
          fontFamily="var(--mono)"
          letterSpacing="1"
          fill="var(--faint)"
        >
          MAILLARD 140 °C
        </text>

        {/* vertical grid */}
        {XTICKS.map((t) => (
          <line
            key={t}
            x1={x(t)}
            x2={x(t)}
            y1={PAD.t}
            y2={H - PAD.b}
            stroke="var(--line)"
            strokeWidth="1"
            opacity={t === 0 ? 0 : 0.55}
          />
        ))}

        {/* series */}
        <path
          d={pathFor(SERIES.pan)}
          fill="none"
          stroke="var(--faint)"
          strokeWidth="1.5"
          strokeDasharray="5 4"
        />
        <path
          className="draw"
          d={pathFor(SERIES.surface)}
          fill="none"
          stroke="var(--ember)"
          strokeWidth="2"
          strokeLinejoin="round"
        />
        <path
          className="draw"
          d={pathFor(SERIES.core)}
          fill="none"
          stroke="var(--blue)"
          strokeWidth="2.25"
          strokeLinejoin="round"
        />

        {/* crosshair */}
        {h !== null && (
          <g>
            <line
              x1={x(SERIES.time[h])}
              x2={x(SERIES.time[h])}
              y1={PAD.t}
              y2={H - PAD.b}
              stroke="var(--ink)"
              strokeWidth="1"
              opacity="0.35"
            />
            <circle cx={x(SERIES.time[h])} cy={y(SERIES.surface[h])} r="3.5" fill="var(--ember)" />
            <circle cx={x(SERIES.time[h])} cy={y(SERIES.core[h])} r="3.5" fill="var(--blue)" />
            <g transform={`translate(${Math.min(x(SERIES.time[h]) + 10, W - 150)}, ${PAD.t + 6})`}>
              <rect width="140" height="62" fill="var(--paper)" stroke="var(--line)" />
              <text x="10" y="18" fontSize="10" fontFamily="var(--mono)" fill="var(--muted)">
                t = {SERIES.time[h]}s
              </text>
              <text x="10" y="34" fontSize="10" fontFamily="var(--mono)" fill="var(--ember)">
                surface {SERIES.surface[h].toFixed(0)} °C
              </text>
              <text x="10" y="50" fontSize="10" fontFamily="var(--mono)" fill="var(--blue)">
                core {SERIES.core[h].toFixed(1)} °C
              </text>
            </g>
          </g>
        )}

        {/* axis labels */}
        {XTICKS.map((t) => (
          <text
            key={`x${t}`}
            x={x(t)}
            y={H - PAD.b + 18}
            textAnchor="middle"
            fontSize="9.5"
            fontFamily="var(--mono)"
            fill="var(--faint)"
          >
            {t}s
          </text>
        ))}
      </svg>

      <div className="chart-cap">
        <span>250 g steak · 12 mm slab · 1.2 kW pan</span>
        <span>hover for values</span>
      </div>
    </div>
  );
}
