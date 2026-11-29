import type { Config } from "tailwindcss";

// Design System v1：语义 token 接进 Tailwind；preflight 关闭，避免覆盖既有语义 CSS。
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
      },
      spacing: {
        1: "var(--space-1)",
        2: "var(--space-2)",
        3: "var(--space-3)",
        4: "var(--space-4)",
        5: "var(--space-5)",
        6: "var(--space-6)",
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
    },
  },
  plugins: [],
};

export default config;
