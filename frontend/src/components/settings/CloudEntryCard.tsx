"use client";

// 云端配置卡（spec-m2 §3）：名称 / 类型 tag / 模型 / 端点 / 脱敏 key，
// 点卡片选中生效，右上角编辑 / 删除（删除由父级二次确认）。
import { Button } from "@/components/ui/Button";
import { tagOk, tagRam } from "@/lib/uiText";
import type { CloudEntryView } from "@/lib/types";
import {
  cloudCard,
  cloudCardActions,
  cloudCardHead,
  cloudCardMeta,
  cloudCardName,
  cloudCardTags,
} from "./settingsClasses";

const KIND_LABEL: Record<CloudEntryView["kind"], string> = {
  custom: "自定义兼容",
  openai: "OpenAI 官方",
  claude: "Claude 官方",
};

interface CloudEntryCardProps {
  entry: CloudEntryView;
  active: boolean;
  testing: boolean;
  onPick: (id: string) => void;
  onEdit: (entry: CloudEntryView) => void;
  onRemove: (id: string) => void;
}

export function CloudEntryCard({
  entry,
  active,
  testing,
  onPick,
  onEdit,
  onRemove,
}: CloudEntryCardProps) {
  return (
    <div
      className={cloudCard(active)}
      role="button"
      tabIndex={0}
      aria-pressed={active}
      title="点一下选中 · 右上角编辑 / 删除"
      onClick={() => !testing && onPick(entry.id)}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          if (!testing) onPick(entry.id);
        }
      }}
    >
      <div className={cloudCardHead}>
        <span className={cloudCardName}>{entry.name}</span>
        {testing ? (
          <span
            className="h-[9px] w-[9px] animate-ui-spin rounded-full border-2 border-line border-t-accent motion-reduce:animate-none"
            aria-label="测试中"
          />
        ) : (
          <span className={cloudCardActions}>
            <Button
              variant="ghost"
              size="xs"
              aria-label={`编辑 ${entry.name}`}
              onClick={(e) => {
                e.stopPropagation();
                onEdit(entry);
              }}
            >
              编辑
            </Button>
            <Button
              variant="ghost"
              size="xs"
              aria-label={`删除 ${entry.name}`}
              onClick={(e) => {
                e.stopPropagation();
                onRemove(entry.id);
              }}
            >
              ×
            </Button>
          </span>
        )}
      </div>
      <div className={cloudCardMeta}>
        {entry.model} · {entry.baseUrl.replace(/^https?:\/\//, "")}
      </div>
      <div className={cloudCardTags}>
        <span className={tagRam}>{KIND_LABEL[entry.kind]}</span>
        <span className={tagRam}>key {entry.maskedKey || "—"}</span>
        {active ? <span className={tagOk}>使用中</span> : null}
      </div>
    </div>
  );
}
