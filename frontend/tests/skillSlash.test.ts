import { describe, expect, it } from "vitest";
import {
  detectSlashQuery,
  filterSkills,
  MAX_PINNED_SKILLS,
  stripSlashQuery,
  toSlashCandidates,
} from "@/lib/skillSlash";

describe("skillSlash", () => {
  it("detects / at line start and after whitespace", () => {
    expect(detectSlashQuery("/gmp", 4)).toEqual({ start: 0, query: "gmp" });
    expect(detectSlashQuery("hi /qa", 6)).toEqual({ start: 3, query: "qa" });
    expect(detectSlashQuery("/", 1)).toEqual({ start: 0, query: "" });
  });

  it("does not trigger mid-token slash", () => {
    expect(detectSlashQuery("a/b", 3)).toBeNull();
    expect(detectSlashQuery("https://x", 9)).toBeNull();
  });

  it("strips the active /query fragment", () => {
    expect(stripSlashQuery("hi /gmp more", { start: 3, query: "gmp" })).toEqual({
      value: "hi  more",
      cursor: 3,
    });
  });

  it("filters by id / name / description", () => {
    const skills = [
      { id: "gmp-qa", name: "GMP 助手", description: "洁净区" },
      { id: "mail", name: "邮件", description: "inbox" },
    ];
    expect(filterSkills(skills, "gmp").map((s) => s.id)).toEqual(["gmp-qa"]);
    expect(filterSkills(skills, "洁净").map((s) => s.id)).toEqual(["gmp-qa"]);
    expect(filterSkills(skills, "").length).toBe(2);
  });

  it("excludes engine and invalid packs from candidates", () => {
    const rows = [
      { id: "daily-summary", name: "日", description: "d", valid: true },
      { id: "weekly-summary", name: "周", description: "d", valid: true },
      { id: "bad", name: "坏", description: "", valid: false },
      { id: "ok", name: "好", description: "x", valid: true },
    ];
    expect(toSlashCandidates(rows).map((s) => s.id)).toEqual(["ok"]);
  });

  it("caps simultaneous pins at 2", () => {
    expect(MAX_PINNED_SKILLS).toBe(2);
  });
});
