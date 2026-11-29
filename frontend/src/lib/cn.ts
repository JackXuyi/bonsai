// className 拼接（轻量版）：不引入 clsx / tailwind-merge 依赖。
export function cn(...parts: Array<string | false | null | undefined>): string {
  return parts.filter(Boolean).join(" ");
}
