/**
 * composer 的 Enter 提交判定（从 ui/main.js 的 keydown 逻辑抽出）。
 * @returns true = 阻止提交（换行、IME 组字中，或 IME keyCode 229）
 *
 * 注：macOS WKWebView / 部分 Chromium 在回车确认候选时，keydown 上
 * `isComposing` 可能已是 false，需同时看 legacy `keyCode === 229`。
 */
export function shouldBlockSubmit(
  isComposing: boolean,
  key: string,
  shiftKey: boolean,
  keyCode?: number
): boolean {
  if (key !== "Enter") return true;
  if (shiftKey) return true;
  return isImeKey(isComposing, keyCode);
}

/** IME 组字中或处理中的按键（确认候选等），不应触发业务快捷键。 */
export function isImeKey(isComposing: boolean, keyCode?: number): boolean {
  return isComposing || keyCode === 229;
}
