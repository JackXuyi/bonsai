"use client";

// 链路追踪入口（spec-s8）：/trace?turn= / ?event=；Companion 二级顶栏。
import { Suspense } from "react";
import { useSearchParams } from "next/navigation";
import { TraceView } from "@/components/trace/TraceView";
import { SecondaryChrome } from "@/components/layout/SecondaryChrome";
import { cn } from "@/lib/cn";
import { hintLine } from "@/lib/uiText";
import { tabBody } from "@/components/layout/chromeClasses";
import { traceEmpty } from "@/components/trace/traceClasses";

function TraceByQuery() {
  const sp = useSearchParams();
  const turnId = Number(sp.get("turn"));
  const eventId = Number(sp.get("event"));
  return (
    <TraceView
      turnId={Number.isFinite(turnId) && turnId > 0 ? turnId : undefined}
      eventId={Number.isFinite(eventId) && eventId > 0 ? eventId : undefined}
    />
  );
}

export default function TraceIndexPage() {
  return (
    <>
      <SecondaryChrome title="生成链路" />
      <div className={tabBody}>
        <Suspense fallback={<p className={cn(hintLine, traceEmpty)}>链路读取中…</p>}>
          <TraceByQuery />
        </Suspense>
      </div>
    </>
  );
}
