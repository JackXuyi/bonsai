// 会话统计条的细线图标：颜色继承 currentColor，尺寸由外层决定。
export function SessionStatsClockGlyph() {
  return (
    <svg viewBox="0 0 16 16" width="14" height="14">
      <circle cx="8" cy="8" r="6.25" fill="none" stroke="currentColor" strokeWidth="1.25" />
      <path
        d="M8 4.5v4l2.5 1.5"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.25"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function SessionStatsTokenGlyph() {
  return (
    <svg viewBox="0 0 16 16" width="14" height="14">
      <ellipse
        cx="8"
        cy="3.6"
        rx="4.6"
        ry="1.9"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.25"
      />
      <path
        d="M3.4 3.6v4.2c0 1.05 2.06 1.9 4.6 1.9s4.6-.85 4.6-1.9V3.6M3.4 7.8v4.2c0 1.05 2.06 1.9 4.6 1.9s4.6-.85 4.6-1.9V7.8"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.25"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function SessionStatsRingGlyph({ pct }: { pct: number }) {
  const dash = Math.round(Math.max(0, Math.min(100, pct)));
  return (
    <svg viewBox="0 0 16 16" width="14" height="14">
      <circle
        cx="8"
        cy="8"
        r="5.5"
        fill="none"
        stroke="currentColor"
        strokeOpacity="0.25"
        strokeWidth="1.5"
      />
      <circle
        className="session-stats-ring-arc"
        cx="8"
        cy="8"
        r="5.5"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
        pathLength={100}
        strokeDasharray={`${dash} 100`}
        transform="rotate(-90 8 8)"
      />
    </svg>
  );
}
