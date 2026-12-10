import { describe, expect, it, vi, beforeEach } from "vitest";
import { render } from "@testing-library/react";
import { SettingsRedirect } from "@/components/settings/SettingsRedirect";

const replace = vi.fn();

vi.mock("next/navigation", () => ({
  useRouter: () => ({ replace }),
}));

describe("SettingsRedirect", () => {
  beforeEach(() => {
    replace.mockClear();
  });

  it("挂载后跳到对应设置分区", () => {
    render(<SettingsRedirect section="memory" />);
    expect(replace).toHaveBeenCalledWith(
      "/settings?section=memory&tab=browse"
    );
  });
});
