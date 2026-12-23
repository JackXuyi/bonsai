import { describe, expect, it, beforeEach, afterEach } from "vitest";
import { applyTheme, readStoredThemeId, themeById, DEFAULT_THEME } from "@/lib/theme";

describe("theme", () => {
  beforeEach(() => {
    localStorage.removeItem("bonsai-theme");
    document.documentElement.removeAttribute("data-theme");
  });

  afterEach(() => {
    localStorage.removeItem("bonsai-theme");
  });

  it("默认 whale，applyTheme 写入 data-theme 与 CSS 变量", () => {
    expect(DEFAULT_THEME).toBe("whale");
    expect(themeById("nope").id).toBe("whale");
    applyTheme("whale");
    expect(document.documentElement.getAttribute("data-theme")).toBe("whale");
    expect(document.documentElement.style.getPropertyValue("--bg")).toBe("#e8ecf6");
    expect(document.documentElement.style.getPropertyValue("--card")).toBe("#ffffff");
    expect(document.documentElement.style.getPropertyValue("--muted")).toBe("#4a5366");
    applyTheme("moss");
    expect(document.documentElement.getAttribute("data-theme")).toBe("moss");
    expect(document.documentElement.style.getPropertyValue("--accent")).toBe("#4c8c2b");
    expect(document.documentElement.style.getPropertyValue("--line")).toBe("#d4ccb8");
    expect(readStoredThemeId()).toBe("moss");
  });
});
