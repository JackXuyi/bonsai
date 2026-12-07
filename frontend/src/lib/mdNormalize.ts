// Markdown 预处理与流式围栏检测（plan-md-rich-render）。

/**
 * 代码区外：先把裸 `$`（含金额）收成 `\$`，保留已有 `$$…$$`；
 * 再把 `\[…\]`→`$$…$$`、`\(...\)`→`$…$`。
 * 配合 remark-math `singleDollarTextMath: true`——等价于方案「单 $ 不当公式」，
 * 因原文裸 `$` 已转义，只有归一化后的行内公式会进 KaTeX。
 */
export function normalizeMathDelimiters(src: string): string {
  return mapOutsideCode(src, (chunk) => {
    let s = escapeBareDollars(chunk);
    s = s.replace(/\\\[([\s\S]*?)\\\]/g, (_m, body: string) => {
      return `$$\n${body.trim()}\n$$`;
    });
    s = s.replace(/\\\(([\s\S]*?)\\\)/g, (_m, body: string) => {
      return `$${body}$`;
    });
    return s;
  });
}

function escapeBareDollars(s: string): string {
  let out = "";
  let i = 0;
  while (i < s.length) {
    if (s.startsWith("$$", i)) {
      const end = s.indexOf("$$", i + 2);
      if (end >= 0) {
        out += s.slice(i, end + 2);
        i = end + 2;
        continue;
      }
    }
    if (s[i] === "\\" && s[i + 1] === "$") {
      out += "\\$";
      i += 2;
      continue;
    }
    if (s[i] === "$") {
      out += "\\$";
      i += 1;
      continue;
    }
    out += s[i];
    i += 1;
  }
  return out;
}

function mapOutsideCode(src: string, fn: (plain: string) => string): string {
  const parts: string[] = [];
  let i = 0;
  const n = src.length;
  while (i < n) {
    if (src.startsWith("```", i)) {
      const end = src.indexOf("```", i + 3);
      if (end < 0) {
        parts.push(src.slice(i));
        break;
      }
      parts.push(src.slice(i, end + 3));
      i = end + 3;
      continue;
    }
    if (src[i] === "`") {
      const end = src.indexOf("`", i + 1);
      if (end < 0) {
        parts.push(src.slice(i));
        break;
      }
      parts.push(src.slice(i, end + 1));
      i = end + 1;
      continue;
    }
    let j = i;
    while (j < n && !src.startsWith("```", j) && src[j] !== "`") j += 1;
    parts.push(fn(src.slice(i, j)));
    i = j;
  }
  return parts.join("");
}

/** 流式：若存在未闭合围栏则返回其语言（小写），否则 null。 */
export function openFenceLanguage(src: string): string | null {
  let open: string | null = null;
  const lines = src.split("\n");
  for (const line of lines) {
    const m = /^```([\w+-]*)\s*$/.exec(line);
    if (!m) continue;
    if (open === null) open = (m[1] || "text").toLowerCase();
    else open = null;
  }
  return open;
}
