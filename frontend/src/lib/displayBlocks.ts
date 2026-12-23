// 对话气泡结构化展示块的小格式化器（plan-chat-structured-display v2）。
// 数据由 Rust 投影并校验；这里只做展示用的纯函数，不发明第二套数据。
import type { AgendaItem } from "@/lib/types";

/** 来源卡的弱标签：域名（去掉 www.）。解析失败返回空串，宁缺勿假。 */
export function webHitHost(url: string): string {
  try {
    const u = new URL(url);
    return u.hostname.replace(/^www\./, "");
  } catch {
    return "";
  }
}

/** 从 RFC3339 的本地时间串取 HH:MM（EventItem 的 start_at 是本地时区的
 *  `to_rfc3339()`；扣出原始钟点，不因浏览器时区偏差把日程显示漂移）。 */
function hhmm(iso: string): string | null {
  const m = /T(\d{2}):(\d{2})/.exec(iso);
  return m ? `${m[1]}:${m[2]}` : null;
}

/** 日程卡时间列：全天单列样式；否则起止时间；缺失则不编造。 */
export function agendaTimeLabel(item: AgendaItem): string {
  if (item.all_day) return "全天";
  const start = hhmm(item.start_at);
  if (!start) return "时间未知";
  const end = hhmm(item.end_at);
  return end && end !== start ? `${start}–${end}` : start;
}
