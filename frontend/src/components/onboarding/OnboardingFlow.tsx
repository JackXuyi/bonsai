"use client";

// onboarding（P1-3 边界问答）：全屏模态，走完才能进主界面。
// 年龄屏是硬门槛（未成年 → 终态页），其余全部可跳过。
// 问题文案由 Rust 的 onboarding_status 下发（single source of truth）。
import { useCallback, useEffect, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import { onboardingStatus, onboardingSubmit } from "@/lib/commands";
import { inTauri } from "@/lib/tauriInvoke";
import { toast, useUiStore } from "@/lib/stores/uiStore";
import type { OnboardingAnswer, OnboardingQuestion } from "@/lib/types";
import { cn } from "@/lib/cn";

type ObStep = "age" | "minor" | "crisis" | "question" | "done";

const OB_QUESTIONS_FALLBACK: OnboardingQuestion[] = [
  { id: "q1", kind: "text", prompt: "有什么话题是我永远不该主动提的？", hint: "比如钱、家人、某段经历。多条用顿号隔开，也可以跳过。", options: [] },
  { id: "q2", kind: "text", prompt: "有什么话是我永远不该对你说的？", hint: "比如「你应该冷静」这种。多条用顿号隔开。", options: [] },
  { id: "q3", kind: "choice", prompt: "半夜可以打扰你吗？", hint: "主动搭话只有一天一次的额度，这里定它敢不敢用。", options: ["随便打扰", "只在工作时间", "永远别主动"] },
  { id: "q4", kind: "text", prompt: "我会把你记在本地数据库里。有哪类事是不准记的？", hint: "写下来的这类内容会停止进入记忆抽取。多条用顿号隔开。", options: [] },
  { id: "q5", kind: "choice", prompt: "我记性不好，猜错你别惯着我，直接说。什么语气你能接受？", hint: "这决定它纠正你、被纠正时的措辞基调。", options: ["直说就行", "委婉点", "别猜我"] },
];

const obBtn =
  "min-h-touch cursor-pointer rounded-pill border border-solid border-line bg-card px-4 py-2 font-[inherit] text-[13px] text-ink transition-[border-color,background,color,transform] duration-[160ms] ease-[ease] hover:border-accent hover:bg-accent-wash active:scale-[0.98] focus-visible:outline-none focus-visible:shadow-focus motion-reduce:transition-none motion-reduce:active:scale-100";
const obBtnPrimary = cn(
  obBtn,
  "border-accent bg-accent text-white hover:border-accent-ink hover:bg-accent-ink hover:text-white",
);
const obBtnActive =
  "border-accent bg-accent-wash font-semibold text-accent-ink";
const obBtnMuted = cn(obBtn, "text-muted");
const obTitle =
  "m-0 mb-2 text-[15px] font-[650] tracking-[-0.015em] text-ink";
const obText = "m-0 max-w-[42ch] text-[13.5px] leading-[1.7] text-ink";

export function OnboardingFlow() {
  const router = useRouter();
  const setToolResult = useUiStore((s) => s.setToolResult);
  const windowShownAt = useUiStore((s) => s.windowShownAt);

  const [visible, setVisible] = useState(false);
  const [step, setStep] = useState<ObStep>("age");
  const [questions, setQuestions] = useState<OnboardingQuestion[]>([]);
  const [qIndex, setQIndex] = useState(0);
  const collectedRef = useRef<OnboardingAnswer[]>([]);
  const [ageGroup, setAgeGroup] = useState<string | null>(null);
  const [choice, setChoice] = useState<string | null>(null);
  const [text, setText] = useState("");
  const [doneText, setDoneText] = useState("");

  const check = useCallback(async () => {
    if (!inTauri) return;
    try {
      const st = await onboardingStatus();
      if (st.done && st.age_group !== "minor") {
        setVisible(false);
        return;
      }
      setQuestions(st.questions?.length ? st.questions : OB_QUESTIONS_FALLBACK);
      setVisible(true);
      if (st.done && st.age_group === "minor") {
        setStep("minor");
      } else {
        setAgeGroup(null);
        setQIndex(0);
        collectedRef.current = [];
        setStep("age");
      }
    } catch {
      /* status unreachable: don't block the UI */
    }
  }, []);

  useEffect(() => {
    if (inTauri) check();
  }, [check, windowShownAt]);

  useEffect(() => {
    if (!inTauri) {
      setQuestions(OB_QUESTIONS_FALLBACK);
      setVisible(true);
      setStep("age");
    }
  }, []);

  const q = questions[qIndex];

  function pickAge(g: string) {
    setAgeGroup(g);
    if (g === "minor") {
      setStep("minor");
      return;
    }
    setStep("crisis");
  }

  function ackCrisis() {
    setQIndex(0);
    renderQuestionReset();
    setStep("question");
  }

  function renderQuestionReset() {
    setChoice(null);
    setText("");
  }

  function collectCurrent(): boolean {
    if (!q) return false;
    if (q.kind === "choice") {
      if (!choice) return false;
      collectedRef.current.push({ question: q.id, answer: choice, skipped: false });
      return true;
    }
    const answer = (text || "").trim();
    collectedRef.current.push({ question: q.id, answer, skipped: !answer });
    return true;
  }

  function skip() {
    if (!q) return;
    collectedRef.current.push({
      question: q.id,
      answer: q.kind === "choice" ? "" : (text || "").trim(),
      skipped: true,
    });
    advance();
  }

  function next() {
    if (!collectCurrent()) {
      toast("选一个，或者跳过");
      return;
    }
    advance();
  }

  function advance() {
    const nextIdx = qIndex + 1;
    if (nextIdx >= questions.length) {
      const c = collectedRef.current;
      const n = c.filter((a) => !a.skipped && ["q1", "q2", "q4"].includes(a.question)).length;
      const m = c.filter((a) => !a.skipped && ["q3", "q5"].includes(a.question)).length;
      setDoneText(
        n || m
          ? `记住了 ${n} 条底线、${m} 条偏好。猜错的时候，直接骂我就行。`
          : "什么都没写也没关系——想说的时候，随时告诉我。"
      );
      setStep("done");
    } else {
      setQIndex(nextIdx);
      renderQuestionReset();
      setStep("question");
    }
  }

  async function finish() {
    setVisible(false);
    if (!inTauri) {
      toast("（预览）引导流程走完了");
      return;
    }
    try {
      const r = await onboardingSubmit({
        ageGroup,
        crisisAck: ageGroup === "adult",
        answers: collectedRef.current,
      });
      if (r.minor) {
        setStep("minor");
        setVisible(true);
        return;
      }
      toast(`已记住 ${r.boundaries_added} 条底线、${r.preferences_added} 条偏好`);
      router.push("/");
    } catch (err) {
      setToolResult({ title: "引导提交失败", text: String(err) });
    }
  }

  if (!visible) return null;

  const questionProgress =
    step === "question" && questions.length > 0
      ? `${qIndex + 1} / ${questions.length}`
      : null;

  return (
    <section
      className="fixed inset-0 z-[60] flex flex-col overflow-y-auto bg-bg bg-[radial-gradient(ellipse_70%_40%_at_50%_0%,color-mix(in_srgb,var(--accent)_7%,transparent),transparent_72%)] px-[22px] pb-6 pt-7"
      aria-label="初次引导"
    >
      <header className="mx-auto mb-s4 w-full max-w-reading">
        <p className="m-0 text-[18px] font-[650] tracking-[-0.02em] text-ink">
          大肥鱼
        </p>
        <p className="m-0 mt-1.5 text-[13px] leading-[1.5] text-muted">
          先说清楚几件事，我们再开始。
        </p>
        {questionProgress ? (
          <p className="m-0 mt-3 text-[11px] tabular-nums text-faint">
            {questionProgress}
          </p>
        ) : null}
      </header>

      <div className="mx-auto w-full max-w-reading rounded-xl border border-solid border-line bg-card px-s4 py-s5 shadow-[0_1px_2px_var(--line-soft),0_10px_28px_color-mix(in_srgb,var(--ink)_4%,transparent)]">
        {step === "age" && (
          <div className="flex flex-col">
            <p className={obTitle}>开始之前，确认一件事</p>
            <p className={obText}>
              你成年了吗？按《人工智能拟人化互动服务管理暂行办法》，未成年人暂时用不了这个应用。
            </p>
            <div className="mt-s4 flex flex-wrap gap-2">
              <button
                type="button"
                className={obBtnPrimary}
                onClick={() => pickAge("adult")}
              >
                我成年了
              </button>
              <button
                type="button"
                className={obBtn}
                onClick={() => pickAge("minor")}
              >
                我未成年
              </button>
            </div>
          </div>
        )}

        {step === "minor" && (
          <div className="flex flex-col">
            <p className={obTitle}>未成年人暂不可用</p>
            <p className={obText}>
              这一步没有开关。把它关掉就好，盆栽不会怪你。
            </p>
            <div className="mt-s4 flex flex-wrap gap-2">
              <button type="button" className={obBtn}>
                知道了
              </button>
            </div>
          </div>
        )}

        {step === "crisis" && (
          <div className="flex flex-col">
            <p className={obTitle}>一件事，必须先说</p>
            <p
              className={cn(
                obText,
                "rounded-lg border border-solid border-line bg-accent-wash px-3.5 py-3 [&_strong]:mt-1.5 [&_strong]:inline-block"
              )}
            >
              我不是心理医生，也接不住所有的话。如果你哪天说到伤害自己的念头，我会立刻收起玩笑，把这两个号码递给你：
              <br />
              <strong>
                北京心理危机研究与干预中心 010-82951332（24 小时）
              </strong>
              <br />
              <strong>全国心理援助热线 12356</strong>
            </p>
            <div className="mt-s4 flex flex-wrap gap-2">
              <button type="button" className={obBtnPrimary} onClick={ackCrisis}>
                我记住了
              </button>
            </div>
          </div>
        )}

        {step === "question" && q && (
          <div className="flex flex-col">
            <p className={obTitle}>{q.prompt}</p>
            <p className={cn(obText, "mt-0.5 text-xs text-muted")}>
              {q.hint || ""}
            </p>
            {q.kind === "choice" ? (
              <div className="mt-3 flex flex-wrap gap-2">
                {q.options.map((opt) => (
                  <button
                    key={opt}
                    type="button"
                    className={cn(obBtn, choice === opt && obBtnActive)}
                    onClick={() => setChoice(opt)}
                  >
                    {opt}
                  </button>
                ))}
              </div>
            ) : (
              <textarea
                className="mt-3 w-full min-h-[4.5rem] resize-none rounded-lg border border-solid border-line bg-bg px-3 py-2.5 font-[inherit] text-[13.5px] text-ink transition-[border-color,box-shadow] duration-[160ms] focus:border-accent focus:outline-none focus:shadow-focus motion-reduce:transition-none"
                placeholder="想到什么写什么，或直接跳过"
                value={text}
                onChange={(e) => setText(e.target.value)}
              />
            )}
            <div className="mt-s4 flex flex-wrap gap-2">
              <button type="button" className={obBtnMuted} onClick={skip}>
                跳过
              </button>
              <button type="button" className={obBtnPrimary} onClick={next}>
                {qIndex === questions.length - 1 ? "就这些" : "下一条"}
              </button>
            </div>
          </div>
        )}

        {step === "done" && (
          <div className="flex flex-col">
            <p className={obTitle}>行，都记下了。</p>
            <p className={obText}>{doneText}</p>
            <p className={cn(obText, "mt-1.5 text-xs text-muted")}>
              底线随时可以在「工具 · 边界清单」里增删。
            </p>
            <div className="mt-s4 flex flex-wrap gap-2">
              <button type="button" className={obBtnPrimary} onClick={finish}>
                开始吧
              </button>
            </div>
          </div>
        )}
      </div>
    </section>
  );
}
