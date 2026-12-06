"use client";

// 二级页顶栏：← + 标题（设置索引/详情、trace）。
import Link from "next/link";
import {
  chromeBack,
  secondaryChrome,
  secondaryChromeCenter,
  secondaryChromeSpacer,
  secondaryDesc,
  secondaryTitle,
} from "./chromeClasses";

export interface SecondaryChromeProps {
  title: string;
  /** 可选分区说明，出现在标题下方。 */
  description?: string;
  /** 返回目标；默认对话。 */
  backHref?: string;
  backLabel?: string;
}

export function SecondaryChrome({
  title,
  description,
  backHref = "/",
  backLabel = "返回对话",
}: SecondaryChromeProps) {
  return (
    <header className={secondaryChrome(!!description)}>
      <Link href={backHref} className={chromeBack} aria-label={backLabel}>
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <polyline points="15 6 9 12 15 18" />
        </svg>
        <span>{backLabel}</span>
      </Link>
      <div className={secondaryChromeCenter}>
        <h1 className={secondaryTitle}>{title}</h1>
        {description ? <p className={secondaryDesc}>{description}</p> : null}
      </div>
      <span className={secondaryChromeSpacer} aria-hidden="true" />
    </header>
  );
}
