use regex::Regex;
use serde::Serialize;

use crate::common::count_concrete_markers;

const LIMIT: usize = 2200;
const HASHTAG_LIMIT: usize = 5;

const FILLER_TAGS: &[&str] = &[
    "#viral",
    "#fyp",
    "#explore",
    "#explorepage",
    "#foryou",
    "#foryoupage",
    "#trending",
    "#instagood",
    "#love",
    "#follow",
    "#like4like",
    "#reels",
    "#reelsinstagram",
    "#viralreels",
    "#instadaily",
];

#[derive(Debug, Clone, Serialize)]
pub struct CaptionCheck {
    pub check: String,
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CaptionReport {
    pub characters: usize,
    pub limit: usize,
    pub truncate_at: usize,
    pub visible: String,
    pub truncated: bool,
    pub first_line_chars: usize,
    pub hashtags: Vec<String>,
    pub mentions: Vec<String>,
    pub links: Vec<String>,
    pub emoji: usize,
    pub asks: Vec<String>,
    pub checks: Vec<CaptionCheck>,
    pub verdict: String,
}

fn wrap_line(raw: &str, width: usize) -> Vec<String> {
    if raw.is_empty() {
        return vec![String::new()];
    }
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in raw.split_whitespace() {
        if cur.is_empty() {
            cur.push_str(word);
        } else if cur.chars().count() + 1 + word.chars().count() <= width {
            cur.push(' ');
            cur.push_str(word);
        } else {
            lines.push(cur);
            cur = word.to_string();
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn render_box(window: &str, truncated: bool) {
    let width = 52;
    println!("\n  WHAT THE FEED SHOWS");
    println!("  +{}+", "-".repeat(width + 2));
    let mut lines = Vec::new();
    for raw in window.split('\n') {
        lines.extend(wrap_line(raw, width));
    }
    for line in lines.iter().take(8) {
        println!("  | {:<width$} |", line, width = width);
    }
    let tail = if truncated {
        "... more"
    } else {
        "(whole caption fits)"
    };
    let dashes = (width + 2).saturating_sub(tail.len() + 2);
    println!("  +{} {tail} +", "-".repeat(dashes));
}

pub fn analyse(text: &str, cut: usize, keywords: &[String]) -> CaptionReport {
    let stripped = text.trim();
    let chars = stripped.chars().count();
    let first_line = stripped.split('\n').next().unwrap_or("").trim();

    let tag_re = Regex::new(r"(?:^|\s)(#[A-Za-z0-9_]+)").unwrap();
    let mention_re = Regex::new(r"(?:^|\s)(@[A-Za-z0-9_.]+)").unwrap();
    let link_re =
        Regex::new(r"(?i)https?://\S+|\bwww\.\S+|\b[a-z0-9-]+\.(?:com|co|io|net|org|ai|app)/\S*")
            .unwrap();
    let emoji_re =
        Regex::new(r"[\u{1F300}-\u{1FAFF}\u{2600}-\u{27BF}\u{2190}-\u{21FF}\u{FE0F}]").unwrap();

    let tags: Vec<String> = tag_re
        .captures_iter(stripped)
        .map(|c| c[1].to_string())
        .collect();
    let mentions: Vec<String> = mention_re
        .captures_iter(stripped)
        .map(|c| c[1].to_string())
        .collect();
    let links: Vec<String> = link_re
        .find_iter(stripped)
        .map(|m| m.as_str().to_string())
        .collect();
    let emoji = emoji_re.find_iter(stripped).count();

    let window: String = stripped.chars().take(cut).collect();
    let truncated = chars > cut;

    let ask_specs = [
        (
            r"(?i)\bcomment (?:the word |\x22)?[A-Z0-9]{2,}\b",
            "comment a keyword",
        ),
        (r"(?i)\b(?:dm|message) me\b", "DM me"),
        (r"(?i)\bsave (?:this|it)\b", "save this"),
        (r"(?i)\bshare (?:this|it)\b", "share this"),
        (r"(?i)\bfollow (?:me|for)\b", "follow"),
        (r"(?i)\blink in (?:my )?bio\b", "link in bio"),
        (
            r"(?i)\b(?:swipe|tap) (?:through|left|right|for|to)\b",
            "swipe or tap",
        ),
        (
            r"(?i)\btell me\b|\bwhat would you\b|\bwhich one\b",
            "answer a question",
        ),
    ];
    let asks: Vec<String> = ask_specs
        .iter()
        .filter(|(pat, _)| Regex::new(pat).unwrap().is_match(stripped))
        .map(|(_, label)| (*label).to_string())
        .collect();

    let filler: Vec<&String> = tags
        .iter()
        .filter(|t| FILLER_TAGS.contains(&t.to_lowercase().as_str()))
        .collect();
    let kw: Vec<&str> = keywords
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();

    let mut checks = Vec::new();
    let mut add = |name: &str, status: &str, detail: String| {
        checks.push(CaptionCheck {
            check: name.to_string(),
            status: status.to_string(),
            detail,
        });
    };

    add(
        "LENGTH",
        if chars > LIMIT { "FAIL" } else { "PASS" },
        if chars > LIMIT {
            format!("{chars} / {LIMIT} characters, {} over the limit", chars - LIMIT)
        } else {
            format!("{chars} / {LIMIT} characters")
        },
    );

    if first_line.is_empty() {
        add(
            "FIRST LINE",
            "FAIL",
            "the caption opens on a blank line".to_string(),
        );
    } else if first_line.starts_with('#') || first_line.starts_with('@') {
        add(
            "FIRST LINE",
            "FAIL",
            "opens on a hashtag or a mention, which is the one position worth a sentence".to_string(),
        );
    } else if first_line.chars().count() > cut {
        add(
            "FIRST LINE",
            "WARN",
            format!(
                "{} characters, so it gets cut at {cut} mid-thought. Fine if the cut is a cliffhanger, bad if it is a subordinate clause",
                first_line.chars().count()
            ),
        );
    } else {
        add(
            "FIRST LINE",
            "PASS",
            format!("{} characters, lands whole", first_line.chars().count()),
        );
    }

    let concrete_n = count_concrete_markers(&window);
    add(
        "HOOK IS CONCRETE",
        if concrete_n > 0 { "PASS" } else { "WARN" },
        if concrete_n > 0 {
            format!("{concrete_n} number(s) or name(s) in the visible window")
        } else {
            "0 number(s) or name(s) in the visible window - nothing checkable before the tap"
                .to_string()
        },
    );

    if tags.len() > HASHTAG_LIMIT {
        add(
            "HASHTAGS",
            "FAIL",
            format!(
                "{} tags, over Instagram's cap of {HASHTAG_LIMIT}. Tags past the fifth do not count and the block reads as old",
                tags.len()
            ),
        );
    } else if tags.len() == HASHTAG_LIMIT && !filler.is_empty() {
        add(
            "HASHTAGS",
            "WARN",
            format!(
                "{} tags, at the cap, and {} of them generic. Spend the five on topics",
                tags.len(),
                filler.len()
            ),
        );
    } else if !filler.is_empty() {
        let sample = filler
            .iter()
            .take(3)
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        add(
            "HASHTAGS",
            "WARN",
            format!(
                "{} tags, {} of them generic ({sample}). Those describe nothing",
                tags.len(),
                filler.len()
            ),
        );
    } else {
        add(
            "HASHTAGS",
            "PASS",
            if tags.is_empty() {
                "0 tag(s)".to_string()
            } else {
                format!("{} tag(s): {}", tags.len(), tags.join(" "))
            },
        );
    }

    if tags.is_empty() {
        add("TAG PLACEMENT", "PASS", "no tags to place".to_string());
    } else if tags.iter().any(|t| {
        Regex::new(&format!(r"(?:^|\s){}\b", regex::escape(t)))
            .unwrap()
            .is_match(&window)
    }) {
        add(
            "TAG PLACEMENT",
            "WARN",
            "a hashtag is inside the visible window, spending feed space on a label".to_string(),
        );
    } else {
        add(
            "TAG PLACEMENT",
            "PASS",
            "tags are below the fold".to_string(),
        );
    }

    add(
        "LINKS",
        if links.is_empty() { "PASS" } else { "WARN" },
        if links.is_empty() {
            "no dead links in the body".to_string()
        } else {
            format!(
                "{} link(s) in the caption, and captions are not clickable. Move it to the bio or the DM",
                links.len()
            )
        },
    );

    if asks.len() == 1 {
        add(
            "ONE ASK",
            "PASS",
            format!("one call to action: {}", asks[0]),
        );
    } else if asks.is_empty() {
        add(
            "ONE ASK",
            "WARN",
            "no call to action. Decide what this post is for".to_string(),
        );
    } else {
        add(
            "ONE ASK",
            "WARN",
            format!(
                "{} asks ({}). Two asks is the same as none",
                asks.len(),
                asks.join(", ")
            ),
        );
    }

    let density = emoji as f64 * 100.0 / chars.max(1) as f64;
    add(
        "EMOJI",
        if density > 4.0 { "WARN" } else { "PASS" },
        format!(
            "{emoji} emoji, {density:.1} per 100 characters{}",
            if density > 4.0 {
                " - reads as decoration"
            } else {
                ""
            }
        ),
    );

    if !kw.is_empty() {
        let low_full = stripped.to_lowercase();
        let low_win = window.to_lowercase();
        let found: Vec<&str> = kw
            .iter()
            .copied()
            .filter(|k| low_full.contains(&k.to_lowercase()))
            .collect();
        let missing: Vec<&str> = kw
            .iter()
            .copied()
            .filter(|k| !low_full.contains(&k.to_lowercase()))
            .collect();
        let in_win = found
            .iter()
            .filter(|k| low_win.contains(&k.to_lowercase()))
            .count();
        let status = if missing.is_empty() {
            "PASS"
        } else if !found.is_empty() {
            "WARN"
        } else {
            "FAIL"
        };
        let mut detail = format!("{}/{} present", found.len(), kw.len());
        if !found.is_empty() {
            detail.push_str(&format!(", {in_win} in the visible window"));
        }
        if !missing.is_empty() {
            detail.push_str(&format!(". Missing: {}", missing.join(", ")));
        }
        add("SEARCH TERMS", status, detail);
    }

    let fails = checks.iter().filter(|c| c.status == "FAIL").count();
    let warns = checks.iter().filter(|c| c.status == "WARN").count();
    let verdict = if fails > 0 {
        "FIX"
    } else if warns > 0 {
        "REVIEW"
    } else {
        "READY"
    };

    CaptionReport {
        characters: chars,
        limit: LIMIT,
        truncate_at: cut,
        visible: window,
        truncated,
        first_line_chars: first_line.chars().count(),
        hashtags: tags,
        mentions,
        links,
        emoji,
        asks,
        checks,
        verdict: verdict.to_string(),
    }
}

pub fn render(a: &CaptionReport) {
    let head = format!(
        "CAPTION LINT  ·  {} / {} chars  ·  {} hashtags  ·  {} ask(s)",
        a.characters,
        a.limit,
        a.hashtags.len(),
        a.asks.len()
    );
    let width = head.chars().count().max(62);
    println!("\n{head}");
    println!("{}", "=".repeat(width));
    render_box(&a.visible, a.truncated);
    println!();
    for c in &a.checks {
        println!("  {:<5} {:<17} {}", c.status, c.check, c.detail);
    }
    println!("{}", "-".repeat(width));
    println!("  VERDICT  {}\n", a.verdict);
}
