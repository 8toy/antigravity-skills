use std::fs;
use std::io::{self, Read};

use regex::Regex;
use serde::Deserialize;

pub const DEFAULT_SLOP_JSON: &str =
    include_str!("../../instagram-skills/skills/ig-human/slop.json");
pub const DEFAULT_HOOKS_JSON: &str =
    include_str!("../../instagram-skills/skills/ig-reel/hooks.json");

#[derive(Debug, Clone, Deserialize)]
pub struct Lexicon {
    pub invisible: Vec<InvisibleEntry>,
    pub typographic: Vec<TypographicEntry>,
    pub words: Vec<LexEntry>,
    pub phrases: Vec<LexEntry>,
    pub structures: Vec<StructureEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InvisibleEntry {
    pub cp: String,
    pub name: String,
    pub action: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TypographicEntry {
    pub from: String,
    pub to: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LexEntry {
    pub find: String,
    pub replace: String,
    pub family: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StructureEntry {
    pub id: String,
    pub name: String,
    pub regex: String,
    pub fix: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HooksFile {
    pub hooks: Vec<HookFormula>,
    #[serde(default)]
    pub classify_order: Vec<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HookFormula {
    pub id: u32,
    pub name: String,
    #[serde(rename = "match")]
    pub pattern: String,
}

pub fn read_input(path: &str) -> io::Result<String> {
    if path == "-" {
        let mut s = String::new();
        io::stdin().read_to_string(&mut s)?;
        Ok(s)
    } else {
        fs::read_to_string(path)
    }
}

pub fn load_lexicon(path: Option<&str>) -> Result<Lexicon, String> {
    let raw = match path {
        Some(p) => fs::read_to_string(p).map_err(|e| format!("failed reading {p}: {e}"))?,
        None => DEFAULT_SLOP_JSON.to_string(),
    };
    serde_json::from_str(&raw).map_err(|e| format!("invalid slop.json: {e}"))
}

pub fn load_hooks(path: Option<&str>) -> Result<HooksFile, String> {
    let raw = match path {
        Some(p) => fs::read_to_string(p).map_err(|e| format!("failed reading {p}: {e}"))?,
        None => DEFAULT_HOOKS_JSON.to_string(),
    };
    serde_json::from_str(&raw).map_err(|e| format!("invalid hooks.json: {e}"))
}

pub fn clamp(n: f64) -> f64 {
    n.clamp(0.0, 100.0)
}

pub fn scale(value: f64, human: f64, machine: f64) -> f64 {
    if (human - machine).abs() < f64::EPSILON {
        return 50.0;
    }
    clamp((value - machine) / (human - machine) * 100.0)
}

pub fn bar(score: f64, width: usize) -> String {
    let filled = ((score / 100.0) * width as f64).round().clamp(0.0, width as f64) as usize;
    "#".repeat(filled) + &".".repeat(width - filled)
}

pub fn mean(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        0.0
    } else {
        xs.iter().sum::<f64>() / xs.len() as f64
    }
}

pub fn pstdev(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    let m = mean(xs);
    let var = xs.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / xs.len() as f64;
    var.sqrt()
}

pub fn median(xs: &mut [f64]) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = xs.len();
    if n % 2 == 1 {
        Some(xs[n / 2])
    } else {
        Some((xs[n / 2 - 1] + xs[n / 2]) / 2.0)
    }
}

pub fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Strip commas directly between two digits (e.g. "$18,000" -> "$18000").
pub fn strip_thousands_commas(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &ch) in chars.iter().enumerate() {
        if ch == ','
            && i > 0
            && i + 1 < chars.len()
            && chars[i - 1].is_ascii_digit()
            && chars[i + 1].is_ascii_digit()
        {
            continue;
        }
        out.push(ch);
    }
    out
}

/// Insert thousands separators into integer tokens (e.g. 18000 -> 18,000).
pub fn fmt_int_commas(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

pub fn fmt_token_commas(tok: &str) -> String {
    if !tok.is_empty() && tok.bytes().all(|b| b.is_ascii_digit()) {
        if let Ok(v) = tok.parse::<u64>() {
            if v >= 1000 {
                return fmt_int_commas(v);
            }
        }
    }
    tok.to_string()
}

/// Matches Python `(?<!^)\b[A-Z][a-z]{2,}\b` (non-start-of-string capitalized words).
pub fn find_proper_non_start(text: &str) -> Vec<String> {
    let re = Regex::new(r"\b[A-Z][a-z]{2,}\b").unwrap();
    let mut out = Vec::new();
    for m in re.find_iter(text) {
        if m.start() > 0 {
            out.push(m.as_str().to_string());
        }
    }
    out
}

/// Matches Python `re.compile(r"(?<![.!?]\s)(?<!^)\b[A-Z][a-z]{2,}\b", re.MULTILINE)`.
pub fn find_proper_mid_sentence(text: &str) -> Vec<String> {
    let re = Regex::new(r"\b[A-Z][a-z]{2,}\b").unwrap();
    let mut out = Vec::new();
    for line in text.split('\n') {
        for m in re.find_iter(line) {
            if m.start() == 0 {
                continue;
            }
            let prefix = &line[..m.start()];
            let mut chars = prefix.chars().rev();
            let c1 = chars.next();
            let c2 = chars.next();
            if matches!(c1, Some(ws) if ws.is_whitespace())
                && matches!(c2, Some('.') | Some('!') | Some('?'))
            {
                continue;
            }
            out.push(m.as_str().to_string());
        }
    }
    out
}

/// Matches Python CONCRETE_RE: `\$\s?\d|\b\d[\d,.]*\b|(?<!^)\b[A-Z][a-z]{2,}\b` (MULTILINE).
pub fn count_concrete_markers(text: &str) -> usize {
    let num_re = Regex::new(r"\$\s?\d|\b\d[\d,.]*\b").unwrap();
    let mut count = num_re.find_iter(text).count();
    let prop_re = Regex::new(r"\b[A-Z][a-z]{2,}\b").unwrap();
    for line in text.split('\n') {
        for m in prop_re.find_iter(line) {
            if m.start() > 0 {
                count += 1;
            }
        }
    }
    count
}

pub fn build_phrase_regex(find: &str) -> Regex {
    let escaped = regex::escape(find).replace(r"\ ", r"\s+");
    Regex::new(&format!(r"(?i)\b{escaped}\b")).unwrap()
}

/// Python-style half-to-even rounding is close enough with standard `round`, and we match
/// integer display formatting cleanly.
pub fn tc(seconds: f64) -> String {
    let m = (seconds / 60.0).floor() as u64;
    let s = seconds - (m as f64) * 60.0;
    format!("{m}:{s:04.1}")
}
