"use client";

// Composer 底栏「Token 用量」弹层：精确总数 + 缓存命中 / 未缓存输入 / 缓存读取 / 输出。
import { formatExactTokens, type TokenUsageDetail } from "@/lib/sessionStats";
import { SessionStatsTokenGlyph } from "./SessionStatsGlyphs";
import {
  sessionStatsPopover,
  sessionStatsPopoverRows,
  sessionUsageHead,
  sessionUsageRule,
  sessionUsageTitle,
  sessionUsageTotal,
} from "./composerClasses";

export type TokenUsagePopoverProps = {
  id: string;
  detail: TokenUsageDetail;
};

export function TokenUsagePopover({ id, detail }: TokenUsagePopoverProps) {
  return (
    <div id={id} role="dialog" aria-label="Token 用量" className={sessionStatsPopover}>
      <div className={sessionUsageHead}>
        <span className={sessionUsageTitle}>
          <SessionStatsTokenGlyph />
          Token 用量
        </span>
        <span className={sessionUsageTotal}>{formatExactTokens(detail.total)} tok</span>
      </div>
      <div className={sessionUsageRule} />
      <dl className={sessionStatsPopoverRows}>
        {detail.cacheHitPct != null ? (
          <div>
            <dt>缓存命中</dt>
            <dd>{detail.cacheHitPct}%</dd>
          </div>
        ) : null}
        {detail.uncachedInput != null ? (
          <div>
            <dt>未缓存输入</dt>
            <dd>{formatExactTokens(detail.uncachedInput)} tok</dd>
          </div>
        ) : null}
        {detail.cacheRead != null ? (
          <div>
            <dt>缓存读取</dt>
            <dd>{formatExactTokens(detail.cacheRead)} tok</dd>
          </div>
        ) : null}
        {detail.output != null ? (
          <div>
            <dt>输出</dt>
            <dd>{formatExactTokens(detail.output)} tok</dd>
          </div>
        ) : null}
      </dl>
    </div>
  );
}
