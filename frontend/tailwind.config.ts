import type { Config } from "tailwindcss";
import plugin from "tailwindcss/plugin";

// Design System v1：语义 token 接进 Tailwind。
// plan-tailwind-migration D8/A：spacing 用 s1–s6，恢复默认 1–6 尺，避免与社区示例冲突。
// preflight 仍关：M5 评估后保持 false，避免打穿 base.css reset。
const config: Config = {
  content: ["./src/**/*.{ts,tsx}"],
  corePlugins: { preflight: false },
  theme: {
    extend: {
      colors: {
        bg: "var(--bg)",
        "bg-sunk": "var(--bg-sunk)",
        card: "var(--card)",
        pot: "var(--pot)",
        "pot-rim": "var(--pot-rim)",
        trunk: "var(--trunk)",
        leaf: "var(--leaf)",
        "leaf-dark": "var(--leaf-dark)",
        "leaf-light": "var(--leaf-light)",
        ink: "var(--ink)",
        muted: "var(--muted)",
        faint: "var(--faint)",
        accent: "var(--accent)",
        "accent-ink": "var(--accent-ink)",
        "accent-wash": "var(--accent-wash)",
        line: "var(--line)",
        "line-soft": "var(--line-soft)",
        ok: "var(--ok)",
        warn: "var(--warn)",
        danger: "var(--danger)",
      },
      borderRadius: {
        sm: "var(--radius-sm)",
        md: "var(--radius-md)",
        lg: "var(--radius-lg)",
        xl: "var(--radius-xl)",
        pill: "var(--radius-pill)",
      },
      boxShadow: {
        1: "var(--shadow-1)",
        2: "var(--shadow-2)",
        3: "var(--shadow-3)",
        focus: "var(--focus-ring)",
      },
      spacing: {
        s1: "var(--space-1)",
        s2: "var(--space-2)",
        s3: "var(--space-3)",
        s4: "var(--space-4)",
        s5: "var(--space-5)",
        s6: "var(--space-6)",
        touch: "var(--touch-min)",
      },
      fontSize: {
        xs: ["var(--font-size-xs)", { lineHeight: "1.45" }],
        sm: ["var(--font-size-sm)", { lineHeight: "1.5" }],
        md: ["var(--font-size-md)", { lineHeight: "1.55" }],
        lg: ["var(--font-size-lg)", { lineHeight: "1.4" }],
        xl: ["var(--font-size-xl)", { lineHeight: "1.3" }],
      },
      maxWidth: {
        reading: "740px",
        settings: "920px",
      },
      keyframes: {
        "ui-spin": {
          to: { transform: "rotate(360deg)" },
        },
        "ui-shimmer": {
          "0%": { backgroundPosition: "100% 0" },
          "100%": { backgroundPosition: "-100% 0" },
        },
        "tool-pulse": {
          "50%": { opacity: "0.3" },
        },
        "dl-indeterminate": {
          "0%": { transform: "translateX(-120%)" },
          "100%": { transform: "translateX(280%)" },
        },
        "fade-in": {
          from: { opacity: "0", transform: "translateY(3px)" },
          to: { opacity: "1", transform: "none" },
        },
        rise: {
          from: { opacity: "0", transform: "translateY(4px)" },
          to: { opacity: "1", transform: "none" },
        },
        "settings-pane-in": {
          from: { opacity: "0", transform: "translateY(6px)" },
          to: { opacity: "1", transform: "none" },
        },
        blink: {
          to: { visibility: "hidden" },
        },
        "typing-bounce": {
          "0%, 70%, 100%": { transform: "translateY(0)", opacity: "0.45" },
          "35%": { transform: "translateY(-3px)", opacity: "1" },
        },
        ripple: {
          "0%": { opacity: "0.9", transform: "scale(0.6)" },
          "100%": { opacity: "0", transform: "scale(1.35)" },
        },
      },
      animation: {
        "ui-spin": "ui-spin 0.7s linear infinite",
        "ui-shimmer": "ui-shimmer 1.2s linear infinite",
        "tool-pulse": "tool-pulse 1s ease-in-out infinite",
        "dl-indeterminate": "dl-indeterminate 1.1s ease-in-out infinite",
        "fade-in": "fade-in 0.2s ease-out",
        "fade-in-fast": "fade-in 0.18s ease-out",
        "fade-in-slow": "fade-in 0.25s ease-out",
        rise: "rise 0.18s ease-out",
        "settings-pane-in":
          "settings-pane-in 220ms cubic-bezier(0.23, 1, 0.32, 1) both",
        "caret-blink": "blink 1s steps(2, start) infinite",
        "typing-bounce": "typing-bounce 1.1s infinite ease-in-out",
        ripple: "ripple 0.55s ease-out",
      },
    },
  },
  plugins: [
    // [data-theme=ink] 祖先下的主题覆盖（原 bubble/composer CSS）。
    plugin(({ addVariant }) => {
      addVariant("theme-ink", ':is([data-theme="ink"] &)');
    }),
  ],
};

export default config;
