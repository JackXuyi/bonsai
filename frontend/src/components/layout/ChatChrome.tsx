"use client";

// Companion 顶栏：左 ≡ 会话 + 当前会话标题；右 ⚙ 设置，再右产物面板。
import Link from "next/link";
import { useUiStore } from "@/lib/stores/uiStore";
import { sessionTitle, useCurrentSession } from "@/lib/stores/sessionStore";
import { cn } from "@/lib/cn";
import {
  chatChrome,
  chatChromeEnd,
  chatChromeStart,
  chatChromeTitle,
  chromeIconBtn,
} from "./chromeClasses";

export function ChatChrome() {
  const open = useUiStore((s) => s.sessionDrawerOpen);
  const setOpen = useUiStore((s) => s.setSessionDrawerOpen);
  const artifactsOpen = useUiStore((s) => s.artifactPanelOpen);
  const setArtifactsOpen = useUiStore((s) => s.setArtifactPanelOpen);
  const current = useCurrentSession();
  const title = sessionTitle(current);

  return (
    <header className={chatChrome}>
      <div className={chatChromeStart}>
        <button
          type="button"
          className={chromeIconBtn}
          aria-label="会话"
          aria-expanded={open}
          title={open ? "收起会话（⌘⇧O）" : "会话（⌘⇧O）"}
          onClick={() => setOpen(!open)}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <rect x="3" y="4" width="18" height="16" rx="3" />
            <line x1="9" y1="4" x2="9" y2="20" />
          </svg>
        </button>
        <span className={chatChromeTitle} title={title}>
          {title}
        </span>
      </div>

      <div className={chatChromeEnd}>
        <Link
          href="/settings"
          className={chromeIconBtn}
          aria-label="设置"
          title="设置（⌘,）"
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <circle cx="12" cy="12" r="3" />
            <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" />
          </svg>
        </Link>
        <button
          type="button"
          className={cn(chromeIconBtn, artifactsOpen && "bg-accent-wash text-ink")}
          aria-label="产物"
          aria-expanded={artifactsOpen}
          title={artifactsOpen ? "收起产物" : "本会话产物"}
          onClick={() => setArtifactsOpen(!artifactsOpen)}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z" />
            <polyline points="14 3 14 8 19 8" />
            <line x1="9" y1="13" x2="15" y2="13" />
            <line x1="9" y1="17" x2="13" y2="17" />
          </svg>
        </button>
      </div>
    </header>
  );
}
