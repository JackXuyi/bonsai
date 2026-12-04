import { beforeEach, describe, expect, it } from "vitest";
import { render, screen, waitFor } from "@testing-library/react";
import { FaceBitmap } from "@/components/face/model3d/FaceBitmap";
import { resetBakeCacheForTests } from "@/components/face/model3d/frameCache";
import { builtinFatfishSrc } from "@/components/face/skins";

describe("FaceBitmap", () => {
  beforeEach(() => {
    resetBakeCacheForTests();
  });

  it("渲染 img，初始为 PNG 回落", async () => {
    render(<FaceBitmap state="proud" size="xs" />);
    const img = screen.getByTestId("face-bitmap") as HTMLImageElement;
    expect(img.getAttribute("data-size")).toBe("xs");
    expect(img.getAttribute("src")).toBe(builtinFatfishSrc("proud"));
    await waitFor(() => {
      expect(img.getAttribute("src")).toBeTruthy();
    });
  });
});
