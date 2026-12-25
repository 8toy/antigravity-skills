use std::collections::{BTreeMap, BTreeSet};

use regex::Regex;
use serde::Serialize;

use crate::common::{bar, clamp, find_proper_non_start, mean, round1, strip_thousands_commas};

const CHECKS: [&str; 5] = ["LENGTH", "SPECIFICITY", "STAKES", "FRONTLOAD", "ADDRESS"];

const SPOKEN_NUMBERS: &[&str] = &[
    "zero", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven",
    "twelve", "fifteen", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty",
    "ninety", "hundred", "thousand", "million", "billion", "dozen", "half", "twice", "triple",
];

const MONEY_WORDS: &[&str] = &[
    "dollars",
    "dollar",
    "bucks",
    "grand",
    "percent",
    "cents",
    "millionaire",
    "billionaire",
    "revenue",
    "profit",
    "salary",
    "rent",
];

const STAKES: &[&str] = &[
    "stop", "never", "wrong", "mistake", "mistakes", "lost", "lose", "losing", "cost", "costs",
    "broke", "broken", "failed", "failure", "fail", "nobody", "no", "not", "don't", "dont",
    "doesn't", "didn't", "can't", "won't", "quit", "quitting", "fired", "deleted", "delete",
    "killed", "kills", "kill", "replaced", "replaces", "cut", "beat", "free", "paid", "charged",
    "hired", "saved", "first", "banned", "illegal", "worst", "hate", "hated", "wasted", "waste",
    "scam", "lie", "lied", "lying", "truth", "secret", "hidden", "stole", "stolen", "before",
    "until", "instead", "but", "except", "unless", "problem", "risk", "danger", "warning",
    "regret", "wish", "should", "shouldn't", "still", "already", "only", "without", "versus",
    "vs", "actually",
];

const WEAK_OPENERS: &[&str] = &[
    "so", "ok", "okay", "hey", "hi", "hello", "guys", "yo", "alright", "welcome", "today",
    "basically", "honestly", "look", "listen", "um", "just", "let", "lets", "let's", "i wanted",
    "i want", "one of", "have you", "did you", "do you", "are you", "in this", "in today",
    "the thing", "a lot", "there is", "there are", "this is", "it is", "as a", "when it",
    "if you've", "you know",
];

const IMPERATIVES: &[&str] = &[
    "stop", "steal", "copy", "delete", "try", "watch", "read", "save", "use", "build", "make",
    "write", "send", "take", "start", "quit", "never", "always", "don't", "dont", "do", "put",
    "run", "check",
];

#[derive(Debug, Clone, Serialize)]
pub struct CheckResult {
    pub score: f64,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HookReport {
    pub hook: String,
    pub score: f64,
    pub verdict: String,
    pub dealbreakers: Vec<String>,
    pub checks: BTreeMap<String, CheckResult>,
}

pub fn split_words(text: &str) -> Vec<String> {
    let re = Regex::new(r"[A-Za-z0-9$%'’-]+").unwrap();
    let norm = strip_thousands_commas(text);
    re.find_iter(&norm).map(|m| m.as_str().to_string()).collect()
}

fn trim_quotes(s: &str) -> String {
    s.to_lowercase()
        .trim_matches(|c| c == '\'' || c == '’')
        .to_string()
}

pub fn score_hook(text: &str) -> HookReport {
    let trimmed = text.trim();
    let w = split_words(trimmed);
    let low: Vec<String> = w.iter().map(|x| trim_quotes(x)).collect();

    // LENGTH
    let n = w.len();
    let secs = n as f64 / 2.75;
    let chars = trimmed.chars().count();
    let mut len_score = if (5..=12).contains(&n) {
        100.0
    } else if n < 5 {
        clamp(100.0 - (5 - n) as f64 * 20.0)
    } else {
        clamp(100.0 - (n - 12) as f64 * 11.0)
    };
    if chars > 60 {
        len_score -= 12.0;
    }
    let len_res = (
        clamp(len_score),
        format!("{n} words, {chars} chars, ~{secs:.1}s spoken (want 5-12 words)"),
    );

    // SPECIFICITY
    let num_re = Regex::new(
        r"(?i)\$\s?\d[\d,]*(?:\.\d+)?|\b\d[\d,]*(?:\.\d+)?\s?(?:%|k\b|x\b|hrs?\b|hours?\b|mins?\b|minutes?\b|days?\b|weeks?\b|months?\b|years?\b)?",
    )
    .unwrap();
    let nums: Vec<String> = num_re
        .find_iter(trimmed)
        .map(|m| m.as_str().trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let propers: BTreeSet<String> = find_proper_non_start(trimmed).into_iter().collect();
    let spoken: Vec<String> = low
        .iter()
        .filter(|x| SPOKEN_NUMBERS.contains(&x.as_str()) || MONEY_WORDS.contains(&x.as_str()))
        .cloned()
        .collect();
    let spec_hits = nums.len() + propers.len() + spoken.len();
    let spec_score = if spec_hits == 0 {
        15.0
    } else {
        clamp(45.0 + spec_hits as f64 * 30.0)
    };
    let mut found_parts: Vec<String> = nums.iter().take(2).cloned().collect();
    found_parts.extend(propers.iter().take(2).cloned());
    found_parts.extend(spoken.iter().take(2).cloned());
    let spec_detail = if found_parts.is_empty() {
        "0 concrete marker(s) - no number, no name, nothing checkable".to_string()
    } else {
        format!("{spec_hits} concrete marker(s): {}", found_parts.join(", "))
    };

    // STAKES
    let mut markers: Vec<String> = low
        .iter()
        .filter(|x| STAKES.contains(&x.as_str()))
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let price_re = Regex::new(r"\$\s?\d").unwrap();
    if price_re.is_match(trimmed) {
        markers.push("a price".to_string());
    }
    let sn = markers.len();
    let stakes_score = match sn {
        0 => 20.0,
        1 => 70.0,
        _ => 100.0,
    };
    let stakes_detail = if markers.is_empty() {
        "0 tension marker(s) - nothing is at stake in this line".to_string()
    } else {
        format!(
            "{sn} tension marker(s): {}",
            markers.iter().take(4).cloned().collect::<Vec<_>>().join(", ")
        )
    };

    // FRONTLOAD
    let (fl_score, fl_detail) = if w.is_empty() {
        (0.0, "empty".to_string())
    } else {
        let opener = low.iter().take(2).cloned().collect::<Vec<_>>().join(" ");
        let mut penalty = 0.0;
        let mut hit_opener: Option<&str> = None;
        for &weak in WEAK_OPENERS {
            if opener.starts_with(weak) || low[0] == weak {
                penalty = 30.0;
                hit_opener = Some(weak);
                break;
            }
        }
        let mut payload = None;
        for (i, tok) in low.iter().enumerate() {
            let is_num_start = num_re.find(&w[i]).map(|m| m.start() == 0).unwrap_or(false);
            let is_prop = i > 0 && !find_proper_non_start(&format!(" {}", w[i])).is_empty();
            if STAKES.contains(&tok.as_str())
                || SPOKEN_NUMBERS.contains(&tok.as_str())
                || MONEY_WORDS.contains(&tok.as_str())
                || is_num_start
                || is_prop
            {
                payload = Some(i);
                break;
            }
        }
        let (base, where_str) = match payload {
            None => (30.0, "no payload word anywhere in the line".to_string()),
            Some(p) if p <= 3 => (100.0, format!("payload at word {}", p + 1)),
            Some(p) if p <= 6 => (70.0, format!("payload at word {}, could move forward", p + 1)),
            Some(p) => (40.0, format!("payload at word {}, too late", p + 1)),
        };
        let detail = match hit_opener {
            Some(op) => format!("{where_str}; weak opener \"{op}\""),
            None => where_str,
        };
        (clamp(base - penalty), detail)
    };

    // ADDRESS
    let lower_full = trimmed.to_lowercase();
    let re_you = Regex::new(r"\b(you|your|you're|youre|yourself)\b").unwrap();
    let re_first = Regex::new(r"\b(i|my|me|we|our)\b").unwrap();
    let (addr_score, addr_detail) = if re_you.is_match(&lower_full) {
        (100.0, "speaks to the viewer".to_string())
    } else if !low.is_empty() && IMPERATIVES.contains(&low[0].as_str()) {
        (90.0, format!("imperative opener (\"{}\")", low[0]))
    } else if re_first.is_match(&lower_full) {
        (70.0, "first person, no viewer named".to_string())
    } else {
        (35.0, "third person, nobody in the room".to_string())
    };

    // DEALBREAKERS
    let dealbreakers_spec = [
        (
            r"(?i)^\s*(?:stop scrolling|don'?t scroll)",
            "Opens with \"stop scrolling\". Asking for attention proves you have not earned it.",
        ),
        (
            r"(?i)\b(?:in (?:this|today'?s) (?:video|reel)|i'?m going to show you|i'?ll show you how)\b",
            "Video preamble. Delete it and open on the payoff.",
        ),
        (
            r"(?i)^\s*(?:hey |hi |what'?s up |welcome )",
            "Greeting. Nobody came to the feed to be greeted.",
        ),
        (
            r"(?:^|\s)#\w+",
            "Hashtag in the hook. Hashtags belong at the bottom of the caption, if anywhere.",
        ),
        (
            r"[\u{1F300}-\u{1FAFF}\u{2600}-\u{27BF}]",
            "Emoji in the hook. On-screen text at hook size has room for words or for an emoji, not both.",
        ),
    ];
    let mut flags = Vec::new();
    for (pat, msg) in dealbreakers_spec {
        if Regex::new(pat).unwrap().is_match(trimmed) {
            flags.push(msg.to_string());
        }
    }

    let scores = [len_res.0, spec_score, stakes_score, fl_score, addr_score];
    let min_s = scores.iter().copied().fold(f64::INFINITY, f64::min);
    let overall = clamp(mean(&scores) * 0.6 + min_s * 0.4 - flags.len() as f64 * 15.0);
    let verdict = if overall >= 70.0 && min_s >= 55.0 && flags.is_empty() {
        "STRONG"
    } else if overall >= 50.0 {
        "OK"
    } else {
        "WEAK"
    };

    let mut checks = BTreeMap::new();
    checks.insert(
        "LENGTH".into(),
        CheckResult {
            score: round1(len_res.0),
            detail: len_res.1,
        },
    );
    checks.insert(
        "SPECIFICITY".into(),
        CheckResult {
            score: round1(spec_score),
            detail: spec_detail,
        },
    );
    checks.insert(
        "STAKES".into(),
        CheckResult {
            score: round1(stakes_score),
            detail: stakes_detail,
        },
    );
    checks.insert(
        "FRONTLOAD".into(),
        CheckResult {
            score: round1(fl_score),
            detail: fl_detail,
        },
    );
    checks.insert(
        "ADDRESS".into(),
        CheckResult {
            score: round1(addr_score),
            detail: addr_detail,
        },
    );

    HookReport {
        hook: trimmed.to_string(),
        score: round1(overall),
        verdict: verdict.to_string(),
        dealbreakers: flags,
        checks,
    }
}

pub fn render_one(r: &HookReport) {
    println!("\nHOOK SCORE");
    println!("{}", "=".repeat(62));
    println!("  \"{}\"\n", r.hook);
    for name in CHECKS {
        let c = &r.checks[name];
        println!("  {name:<13} {} {:5.1}", bar(c.score, 24), c.score);
        println!("  {:<13} {}", "", c.detail);
    }
    println!("{}", "-".repeat(62));
    println!(
        "  {:<13} {} {:5.1}   {}",
        "HOOK SCORE",
        bar(r.score, 24),
        r.score,
        r.verdict
    );
    for f in &r.dealbreakers {
        println!("\n  DEALBREAKER  {f}");
    }
    if r.verdict != "STRONG" {
        let weakest = CHECKS
            .iter()
            .min_by(|a, b| {
                r.checks[**a]
                    .score
                    .partial_cmp(&r.checks[**b].score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap();
        println!("\n  Weakest property: {weakest}. Fix that one and re-run.");
    }
    println!();
}

pub fn render_table(rows: &[HookReport]) {
    println!("\nHOOK RANKING\n{}", "=".repeat(78));
    for (i, r) in rows.iter().enumerate() {
        let mark = if i == 0 { "->" } else { "  " };
        let snippet: String = if r.hook.chars().count() > 54 {
            r.hook.chars().take(54).collect::<String>() + "..."
        } else {
            r.hook.clone()
        };
        println!("  {mark} {:5.1} {:<6}  {snippet}", r.score, r.verdict);
        let weakest = CHECKS
            .iter()
            .min_by(|a, b| {
                r.checks[**a]
                    .score
                    .partial_cmp(&r.checks[**b].score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap();
        println!(
            "           weakest: {weakest} ({:.0})",
            r.checks[*weakest].score
        );
        if let Some(d) = r.dealbreakers.first() {
            println!("           dealbreaker: {d}");
        }
    }
    println!();
    if let Some(top) = rows.first() {
        if top.score < 50.0 {
            println!("None of these cleared 50. Write a sharper hook and re-run.");
        } else {
            println!("Shoot the top one. If the top one is under 50, none of these are the hook.");
        }
    }
    println!();
}
