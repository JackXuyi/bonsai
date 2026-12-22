"use client";

import type { ReactNode } from "react";
import { cn } from "@/lib/cn";
import { sectionLabel } from "@/lib/uiText";

export function ModelVendorBlock({
  vendor,
  children,
}: {
  vendor: string;
  children: ReactNode;
}) {
  const headingId = `model-vendor-${vendor}`;
  return (
    <section className="flex min-w-0 flex-col gap-1.5" aria-labelledby={headingId}>
      <h3 id={headingId} className={cn(sectionLabel, "m-0")}>
        {vendor}
      </h3>
      {children}
    </section>
  );
}
