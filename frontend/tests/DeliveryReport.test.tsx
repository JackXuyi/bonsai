import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import { DeliveryReport } from "@/components/chat/DeliveryReport";

describe("DeliveryReport", () => {
  it("renders items under 办完汇报", () => {
    render(
      <DeliveryReport
        items={[
          { tool: "mail_send", line: "已发送 → a@b.com · hi" },
          { tool: "calendar_create", line: "已在系统日历创建：评审" },
        ]}
      />
    );
    expect(screen.getByTestId("delivery-report")).toBeTruthy();
    expect(screen.getByText("办完汇报")).toBeTruthy();
    expect(screen.getByText("mail_send")).toBeTruthy();
    expect(screen.getByText(/已发送/)).toBeTruthy();
  });

  it("renders nothing when empty", () => {
    const { container } = render(<DeliveryReport items={[]} />);
    expect(container.firstChild).toBeNull();
  });
});
