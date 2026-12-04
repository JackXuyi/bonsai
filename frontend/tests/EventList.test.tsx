import { describe, expect, it } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { EventList } from "@/components/memory/EventList";
import type { MemoryEventRow } from "@/lib/types";

function row(over: Partial<MemoryEventRow> = {}): MemoryEventRow {
  return {
    id: 1,
    ts: new Date().toISOString(),
    kind: "dialogue",
    content: "帮我看看今天的会",
    role: "user",
    derived: false,
    ...over,
  };
}

describe("EventList", () => {
  it("默认隐藏派生事件，打开后显示 derived 标记", () => {
    const { container } = render(
      <EventList
        rows={[
          row({ id: 1, kind: "dialogue" }),
          row({ id: 2, kind: "face_state", content: "focused", derived: true }),
        ]}
        byKind={[]}
      />
    );
    expect(container.querySelectorAll("[data-derived]")).toHaveLength(1);
    fireEvent.click(screen.getByRole("button", { name: /显示派生/ }));
    const rows = container.querySelectorAll("[data-derived]");
    expect(rows).toHaveLength(2);
    expect(rows[1].className).toContain("dashed");
    expect(rows[1].getAttribute("data-derived")).toBe("1");
  });

  it("时间本地化成「今天 HH:MM」，坏值不给时间", () => {
    const now = new Date();
    const iso = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 14, 2).toISOString();
    const { container } = render(<EventList rows={[row({ ts: iso, content: "x" })]} byKind={[]} />);
    expect(container.textContent).toContain("今天 14:02");

    const { container: broken } = render(
      <EventList rows={[row({ ts: "not-a-time", content: "y" })]} byKind={[]} />
    );
    const brokenRow = broken.querySelector("[data-derived]");
    expect(brokenRow?.querySelectorAll("span")[1]?.textContent).toBe("");
  });

  it("空列表给一句人话而不是空白卡片", () => {
    const { container } = render(<EventList rows={[]} byKind={[]} />);
    expect(container.textContent).toContain("还没有事件");
  });

  it("kind chip 可筛选，再点取消", () => {
    render(
      <EventList
        rows={[
          row({ id: 1, kind: "dialogue", content: "对话一条" }),
          row({ id: 2, kind: "perception", content: "app: bonsai" }),
        ]}
        byKind={[
          { kind: "dialogue", count: 1 },
          { kind: "perception", count: 1 },
        ]}
      />
    );
    expect(screen.getByText("对话一条")).toBeTruthy();
    expect(screen.getByText("app: bonsai")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /perception 1/ }));
    expect(screen.queryByText("对话一条")).toBeNull();
    expect(screen.getByText("app: bonsai")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /perception 1/ }));
    expect(screen.getByText("对话一条")).toBeTruthy();
  });
});
