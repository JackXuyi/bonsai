"use client";

// 云端 opt-in 警示（spec-m2 §4.1）：每会话一次，三条必须说到——
// 文本上传 / 人格与记忆不出机器 / key 明文存在本机。
// 三条入口共用：设置页、Composer 模型芯片、办事 CTA。
import { Button } from "@/components/ui/Button";
import { Dialog } from "@/components/ui/Dialog";
import { optinList } from "@/components/settings/settingsClasses";

interface CloudOptinModalProps {
  onCancel: () => void;
  onConfirm: () => void;
}

export function CloudOptinModal({ onCancel, onConfirm }: CloudOptinModalProps) {
  return (
    <Dialog
      open
      onClose={onCancel}
      title="切换到云端模型？"
      titleId="cloud-optin-title"
      description="之后每一轮对话和记忆抽取的文本都会发送到该服务商，不再只留在本机。"
      actions={
        <>
          <Button variant="ghost" size="sm" onClick={onCancel}>
            还是本地
          </Button>
          <Button variant="primary" size="sm" onClick={onConfirm}>
            我知道了，切
          </Button>
        </>
      }
    >
      <ul className={optinList}>
        <li>人格卡与记忆库不出机器</li>
        <li>危机拦截、年龄门禁照常生效</li>
        <li>API Key 明文存在本机数据库</li>
      </ul>
    </Dialog>
  );
}
