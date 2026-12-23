import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import { DisplayBlocks } from "@/components/chat/DisplayBlocks";
import { agendaTimeLabel, webHitHost } from "@/lib/displayBlocks";
import type { DisplayBlock } from "@/lib/types";

const web: DisplayBlock = {
  kind: "web_hits",
  query: "rust",
  hits: [
    {
      title: "Rust 官网",
      url: "https://www.rust-lang.org/",
      snippet: "Rust 编程语言",
    },
    {
      title: "第二篇",
      url: "https://example.com/b",
      snippet: "",
    },
  ],
};

const item = {
  title: "产品评审",
  start_at: "2026-12-02T10:00:00+08:00",
  end_at: "2026-12-02T11:00:00+08:00",
  all_day: false,
  calendar_name: "工作日历",
};

describe("DisplayBlocks", () => {
  it("web_hits 渲染来源卡：标题链接、摘要、域名", () => {
    const { container } = render(<DisplayBlocks blocks={[web]} />);
    expect(screen.getByTestId("web-hit-card")).toBeTruthy();
    expect(container.textContent).toContain("2 条");
    expect(container.textContent).toContain("rust");
    const link = screen.getByRole("link", { name: "Rust 官网" }) as HTMLAnchorElement;
    expect(link.getAttribute("href")).toBe("https://www.rust-lang.org/");
    expect(link.getAttribute("target")).toBe("_blank");
    expect(container.textContent).toContain("Rust 编程语言");
    expect(container.textContent).toContain("rust-lang.org");
    expect(container.textContent).not.toContain("www.rust-lang.org");
  });

  it("calendar_agenda 渲染时间、标题、日历名弱标签", () => {
    const block: DisplayBlock = {
      kind: "calendar_agenda",
      day: "tomorrow",
      items: [item],
    };
    const { container } = render(<DisplayBlocks blocks={[block]} />);
    expect(screen.getByTestId("agenda-card")).toBeTruthy();
    expect(container.textContent).toContain("明天");
    expect(container.textContent).toContain("10:00–11:00");
    expect(container.textContent).toContain("产品评审");
    expect(container.textContent).toContain("工作日历");
    expect(container.querySelector("[data-all-day=false]")).toBeTruthy();
  });

  it("全天单独样式；calendar_next 无下一场不占位", () => {
    const allDay: DisplayBlock = {
      kind: "calendar_next",
      item: { ...item, all_day: true },
    };
    const { container, rerender } = render(<DisplayBlocks blocks={[allDay]} />);
    expect(container.textContent).toContain("全天");
    expect(container.textContent).toContain("下一场");
    expect(container.querySelector("[data-all-day=true]")).toBeTruthy();

    rerender(<DisplayBlocks blocks={[{ kind: "calendar_next", item: null }]} />);
    expect(container.textContent).toBe("");
  });

  it("calendar_search 带关键词；空 blocks 不占位", () => {
    const block: DisplayBlock = {
      kind: "calendar_search",
      query: "预算",
      items: [item],
    };
    const { container, rerender } = render(<DisplayBlocks blocks={[block]} />);
    expect(container.textContent).toContain("「预算」");
    expect(container.textContent).toContain("1 项");
    rerender(<DisplayBlocks blocks={[]} />);
    expect(container.textContent).toBe("");
    rerender(<DisplayBlocks blocks={null} />);
    expect(container.textContent).toBe("");
  });

  it("formatter：域名与时间标签纯函数", () => {
    expect(webHitHost("https://www.example.com/a/b")).toBe("example.com");
    expect(webHitHost("not a url")).toBe("");
    expect(agendaTimeLabel({ ...item, all_day: true })).toBe("全天");
    expect(agendaTimeLabel(item)).toBe("10:00–11:00");
    expect(
      agendaTimeLabel({ ...item, start_at: "bad", end_at: "bad" })
    ).toBe("时间未知");
  });
});
