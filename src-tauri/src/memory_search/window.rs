//! Date-window parsing for memory recall queries.

use chrono::{Datelike, NaiveDate, Weekday};

use super::gate::normalise;

// ---------------------------------------------------------------- date window

/// Simple Chinese-numeral → digit for the "N天前" family (1..=10).
fn cn_numeral(c: char) -> Option<u32> {
    match c {
        '一' => Some(1),
        '二' | '两' => Some(2),
        '三' => Some(3),
        '四' => Some(4),
        '五' => Some(5),
        '六' => Some(6),
        '七' => Some(7),
        '八' => Some(8),
        '九' => Some(9),
        '十' => Some(10),
        _ => None,
    }
}

/// Number immediately before `unit_start`: ASCII digits first, then the
/// one-ten Chinese numerals. Returns (value, span_start).
fn number_before(t: &[char], unit_start: usize) -> Option<(u32, usize)> {
    let mut start = unit_start;
    while start > 0 && t[start - 1].is_ascii_digit() {
        start -= 1;
    }
    if start < unit_start {
        let digits: String = t[start..unit_start].iter().collect();
        return digits
            .parse::<u32>()
            .ok()
            .filter(|n| *n > 0)
            .map(|n| (n, start));
    }
    while start > 0 && cn_numeral(t[start - 1]).is_some() {
        start -= 1;
    }
    if start < unit_start {
        let n = t[start..unit_start]
            .iter()
            .filter_map(|c| cn_numeral(*c))
            .sum::<u32>();
        return Some((n, start)).filter(|(n, _)| (1..=10).contains(n));
    }
    None
}

fn span_text(t: &[char], start: usize, end: usize) -> String {
    t[start..end].iter().collect()
}

/// Date phrase → local-date window `[start, end)` plus the matched phrase,
/// so keyword extraction can strip exactly what matched. `None` = no date
/// phrase → the caller falls back to the trailing week.
pub fn parse_window(text: &str, today: NaiveDate) -> Option<(NaiveDate, NaiveDate, String)> {
    let t: Vec<char> = normalise(text).chars().collect();
    let at = |s: &str| {
        let sc: Vec<char> = s.chars().collect();
        t.windows(sc.len())
            .position(|w| w == sc)
            .map(|i| (i, i + sc.len()))
    };
    let monday_this_week =
        today - chrono::Duration::days(today.weekday().num_days_from_monday() as i64);

    // Fixed phrases first (longest match wins so 大前天 beats 前天).
    for (phrase, day) in [
        ("大前天", today - chrono::Duration::days(3)),
        ("前天", today - chrono::Duration::days(2)),
        ("昨天", today - chrono::Duration::days(1)),
        ("昨日", today - chrono::Duration::days(1)),
        ("今天", today),
        ("今日", today),
    ] {
        if let Some((s, e)) = at(phrase) {
            return Some((day, day.succ_opt()?, span_text(&t, s, e)));
        }
    }
    // 周X / 星期X / 礼拜X（2026-11-21 turn 12–20：裸「周三」和「周四聊天原文」
    // 都要落到具体单日窗口）。带「上上周/上周/本周/这周」前缀取那一周的周X；
    // 裸周X 取最近一次该星期（今天当天算数）；前缀版落在未来时回退一周
    // （周五说「这周日」= 上周日）。本块必须排在「上上周/上周」整周窗口之前，
    // 否则「上周四」会被整周窗口抢先。
    let weekday_day = |wd: Weekday, base: NaiveDate| -> NaiveDate {
        let day = base + chrono::Duration::days(wd.num_days_from_monday() as i64);
        if day > today {
            day - chrono::Duration::days(7)
        } else {
            day
        }
    };
    for (name, wd) in [
        ("一", Weekday::Mon),
        ("二", Weekday::Tue),
        ("三", Weekday::Wed),
        ("四", Weekday::Thu),
        ("五", Weekday::Fri),
        ("六", Weekday::Sat),
        ("日", Weekday::Sun),
        ("天", Weekday::Sun),
    ] {
        // 前缀版（长前缀优先：「上上周四」不许被「上周四」截胡）。
        for (prefix, base) in [
            ("上上周", monday_this_week - chrono::Duration::days(14)),
            ("上周", monday_this_week - chrono::Duration::days(7)),
            ("本周", monday_this_week),
            ("这周", monday_this_week),
            ("上上", monday_this_week - chrono::Duration::days(14)),
            ("上", monday_this_week - chrono::Duration::days(7)),
            ("本", monday_this_week),
            ("这", monday_this_week),
        ] {
            for head in ["周", "星期", "礼拜"] {
                let phrase = format!("{prefix}{head}{name}");
                if let Some((s, e)) = at(&phrase) {
                    let day = weekday_day(wd, base);
                    return Some((day, day.succ_opt()?, span_text(&t, s, e)));
                }
            }
        }
        // 裸周X：最近一次该星期（今天当天算数——周四说「周四」指今天）。
        for head in ["周", "星期", "礼拜"] {
            let phrase = format!("{head}{name}");
            if let Some((s, e)) = at(&phrase) {
                let back =
                    (today.weekday().num_days_from_monday() + 7 - wd.num_days_from_monday()) % 7;
                let day = today - chrono::Duration::days(back as i64);
                return Some((day, day.succ_opt()?, span_text(&t, s, e)));
            }
        }
    }
    if let Some((s, e)) = at("上上周") {
        return Some((
            monday_this_week - chrono::Duration::days(14),
            monday_this_week - chrono::Duration::days(7),
            span_text(&t, s, e),
        ));
    }
    // 「上个周/上个礼拜/上个星期」与「上周」同窗；口语里很常见，漏了会落到本周默认窗。
    for phrase in ["上个星期", "上个礼拜", "上个周", "上周"] {
        if let Some((s, e)) = at(phrase) {
            return Some((
                monday_this_week - chrono::Duration::days(7),
                monday_this_week,
                span_text(&t, s, e),
            ));
        }
    }
    for phrase in ["本周", "这周", "这一周", "这礼拜"] {
        if let Some((s, e)) = at(phrase) {
            return Some((monday_this_week, today.succ_opt()?, span_text(&t, s, e)));
        }
    }
    if let Some((s, e)) = at("一周内").or_else(|| at("最近一周")) {
        return Some((
            today - chrono::Duration::days(7),
            today.succ_opt()?,
            span_text(&t, s, e),
        ));
    }
    if let Some((s, e)) = at("最近").or_else(|| at("近来")) {
        return Some((
            today - chrono::Duration::days(6),
            today.succ_opt()?,
            span_text(&t, s, e),
        ));
    }
    // "N天前" / "N周前" / "N个月(月)前" / "N年前" — fuzzy: 天=单日, 周=整周,
    // 月/年 = 从那天起的七天窗口（口语本来就指大概那阵子）。
    for (unit, step) in [
        ("天前", 1i64),
        ("周前", 7),
        ("个月前", 30),
        ("月前", 30),
        ("年前", 365),
    ] {
        if let Some((s, e)) = at(unit) {
            if let Some((n, ns)) = number_before(&t, s) {
                let back = step * n as i64;
                let begin = today - chrono::Duration::days(back);
                let span = match unit {
                    "天前" => 1,
                    "周前" => 7,
                    _ => 7,
                };
                return Some((
                    begin,
                    begin + chrono::Duration::days(span),
                    span_text(&t, ns, e),
                ));
            }
        }
    }
    // "M月D日/号"（年份被忽略，未来月日回退一年）
    if let Some((ms, me)) = at("月") {
        let month = number_before(&t, ms).map(|(n, _)| n);
        let mut de = me;
        while de < t.len() && t[de].is_ascii_digit() {
            de += 1;
        }
        let day: Option<u32> = if de > me {
            t[me..de].iter().collect::<String>().parse().ok()
        } else {
            None
        };
        if let (Some(m), Some(d)) = (month, day) {
            let label = span_text(&t, ms, de);
            return make_ymd(today, m, d, label);
        }
    }
    // bare "D号/D日" — 本月；超过今天的号数 → 上个月
    for unit in ["号", "日"] {
        if let Some((s, e)) = at(unit) {
            if let Some((d, ns)) = number_before(&t, s) {
                return make_day_of_month(today, d, span_text(&t, ns, e));
            }
        }
    }
    None
}

/// "M月D日" — a future date in this year rolls back one year.
fn make_ymd(
    today: NaiveDate,
    m: u32,
    d: u32,
    label: String,
) -> Option<(NaiveDate, NaiveDate, String)> {
    let this_year = NaiveDate::from_ymd_opt(today.year(), m, d)?;
    if this_year > today {
        let last = NaiveDate::from_ymd_opt(today.year() - 1, m, d)?;
        return Some((last, last.succ_opt()?, label));
    }
    Some((this_year, this_year.succ_opt()?, label))
}

/// "18号" — this month; a day beyond today means last month.
fn make_day_of_month(
    today: NaiveDate,
    d: u32,
    label: String,
) -> Option<(NaiveDate, NaiveDate, String)> {
    let (y, m) = (today.year(), today.month());
    if d > today.day() {
        let (py, pm) = if m == 1 { (y - 1, 12) } else { (y, m - 1) };
        let last = NaiveDate::from_ymd_opt(py, pm, d.min(28))?;
        return Some((last, last.succ_opt()?, label));
    }
    let this_month = NaiveDate::from_ymd_opt(y, m, d)?;
    Some((this_month, this_month.succ_opt()?, label))
}

/// Default when no date phrase: the trailing seven days.
pub(crate) fn fallback_window(today: NaiveDate) -> (NaiveDate, NaiveDate, String) {
    (
        today - chrono::Duration::days(6),
        today.succ_opt().unwrap(),
        "最近一周".into(),
    )
}
