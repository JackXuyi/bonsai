"use client";

// 云端配置卡（spec-m2 §3）：名称 / 类型 tag / 模型 / 端点 / 脱敏 key，
// 点卡片选中生效，右上角编辑 / 删除（删除由父级二次确认）。
import { IconButton } from "@/components/ui/IconButton";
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
      data-testid="cloud-model-card"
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
        <h3 className={cloudCardName} title={entry.name}>
          {entry.name}
        </h3>
        {testing ? (
          <span
            className="h-[9px] w-[9px] animate-ui-spin rounded-full border-2 border-line border-t-accent motion-reduce:animate-none"
            aria-label="测试中"
          />
        ) : (
          <span className={cloudCardActions}>
            <IconButton
              label={`编辑 ${entry.name}`}
              icon="edit"
              size="xs"
              onClick={(e) => {
                e.stopPropagation();
                onEdit(entry);
              }}
            />
            <IconButton
              label={`删除 ${entry.name}`}
              icon="trash"
              size="xs"
              onClick={(e) => {
                e.stopPropagation();
                onRemove(entry.id);
              }}
            />
          </span>
        )}
      </div>
      <p
        className={cloudCardMeta}
        title={`${entry.model} · ${entry.baseUrl.replace(/^https?:\/\//, "")}`}
      >
        {entry.model} · {entry.baseUrl.replace(/^https?:\/\//, "")}
      </p>
      <div className={cloudCardTags}>
        <span className={tagRam}>{KIND_LABEL[entry.kind]}</span>
        <span className={tagRam}>key {entry.maskedKey || "—"}</span>
        {active ? <span className={tagOk}>使用中</span> : null}
      </div>
    </div>
  );
}
