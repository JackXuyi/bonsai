"use client";

import { DiagramFrame } from "./DiagramFrame";
import { prepareHtmlSrcdoc } from "@/lib/htmlPreview";

export type HtmlPreviewFrameProps = {
  source: string;
  pending?: boolean;
  /** 产物面板可加高 */
  tall?: boolean;
};

export function HtmlPreviewFrame({
  source,
  pending,
  tall,
}: HtmlPreviewFrameProps) {
  const srcdoc = prepareHtmlSrcdoc(source);
  return (
    <DiagramFrame title="html" source={source} pending={pending}>
      <iframe
        title="HTML 预览"
        sandbox=""
        srcDoc={srcdoc}
        className={
          tall
            ? "m-0 h-[min(70vh,640px)] w-full border-0 bg-card"
            : "m-0 h-[320px] w-full border-0 bg-card"
        }
        data-testid="html-preview-frame"
      />
    </DiagramFrame>
  );
}
