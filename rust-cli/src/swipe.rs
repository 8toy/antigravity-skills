use std::collections::{BTreeMap, BTreeSet};

use regex::Regex;
use serde::Serialize;

use crate::common::{fmt_int_commas, median, round1, round2, HooksFile};
use crate::hookscore::{score_hook, split_words};

#[derive(Debug, Clone, Serialize)]
pub struct SwipeRow {
    pub account: String,
    pub views: u64,
    pub followers: Option<u64>,
    pub median: Option<u64>,
    pub baseline: u64,
    pub outlier: Option<f64>,
    pub formula_id: Option<u32>,
    pub formula: String,
    pub words: usize,
    pub hook_score: f64,
    pub hook_verdict: String,
    pub hook: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SwipeReport {
    pub baseline: String,
    pub n: usize,
    pub accounts: usize,
    pub reels: Vec<SwipeRow>,
    pub top_formulas: Vec<(String, usize)>,
    pub top_hook_score: Option<f64>,
    pub bottom_hook_score: Option<f64>,
    pub top_words: Option<f64>,
    pub bottom_words: Option<f64>,
    pub unclassified: usize,
}

struct CompiledFormula {
    id: u32,
    name: String,
    re: Regex,
}

fn digits_only(s: &str) -> Option<u64> {
    let d: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    if d.is_empty() {
        None
    } else {
        d.parse::<u64>().ok()
    }
}

fn compile_formulas(hf: &HooksFile) -> Vec<CompiledFormula> {
    let by_id: BTreeMap<u32, _> = hf.hooks.iter().map(|h| (h.id, h)).collect();
    let order: Vec<u32> = if hf.classify_order.is_empty() {
        by_id.keys().copied().collect()
    } else {
        hf.classify_order.clone()
    };
    let mut out = Vec::new();
    for id in order {
        if let Some(h) = by_id.get(&id) {
            if let Ok(re) = Regex::new(&format!("(?i){}", h.pattern)) {
                out.push(CompiledFormula {
                    id: h.id,
                    name: h.name.clone(),
                    re,
                });
            }
        }
    }
    out
}

fn classify(hook: &str, formulas: &[CompiledFormula]) -> (Option<u32>, String) {
    for f in formulas {
        if f.re.is_match(hook) {
            return (Some(f.id), f.name.clone());
        }
    }
    (None, "unclassified".to_string())
}

pub fn analyse(raw: &str, hf: &HooksFile) -> Option<SwipeReport> {
    let lines: Vec<&str> = raw
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .collect();
    if lines.is_empty() {
        return None;
    }

    let head: Vec<String> = lines[0]
        .split('\t')
        .map(|c| c.trim().to_lowercase())
        .collect();
    let (cols, body): (Vec<String>, &[&str]) =
        if head.contains(&"views".to_string()) && head.contains(&"hook".to_string()) {
            (head, &lines[1..])
        } else {
            (
                vec![
                    "account".into(),
                    "followers".into(),
                    "views".into(),
                    "hook".into(),
                ],
                &lines[..],
            )
        };

    let formulas = compile_formulas(hf);
    let mut rows = Vec::new();
    for line in body {
        let cells: Vec<&str> = line.split('\t').collect();
        let get = |name: &str| -> String {
            cols.iter()
                .position(|c| c == name)
                .and_then(|idx| cells.get(idx))
                .map(|s| s.trim().to_string())
                .unwrap_or_default()
        };
        let views = digits_only(&get("views")).unwrap_or(0);
        let hook = get("hook");
        if views == 0 || hook.is_empty() {
            continue;
        }
        let followers = digits_only(&get("followers"));
        let med_val = digits_only(&get("median"));
        let baseline = med_val.or(followers).unwrap_or(0);
        let outlier = if baseline > 0 {
            Some(round2(views as f64 / baseline as f64))
        } else {
            None
        };
        let (formula_id, formula) = classify(&hook, &formulas);
        let hs = score_hook(&hook);
        rows.push(SwipeRow {
            account: get("account"),
            views,
            followers,
            median: med_val,
            baseline,
            outlier,
            formula_id,
            formula,
            words: split_words(&hook).len(),
            hook_score: hs.score,
            hook_verdict: hs.verdict,
            hook,
        });
    }
    if rows.is_empty() {
        return None;
    }

    let used_median = rows.iter().any(|r| r.median.is_some());
    rows.sort_by(|a, b| {
        let ao = a.outlier.unwrap_or(0.0);
        let bo = b.outlier.unwrap_or(0.0);
        bo.partial_cmp(&ao).unwrap_or(std::cmp::Ordering::Equal)
    });

    let third = (rows.len() / 3).max(1);
    let top = &rows[..third];
    let bottom = &rows[rows.len() - third..];

    let mut top_hs: Vec<f64> = top.iter().map(|r| r.hook_score).collect();
    let mut bot_hs: Vec<f64> = bottom.iter().map(|r| r.hook_score).collect();
    let mut top_w: Vec<f64> = top.iter().map(|r| r.words as f64).collect();
    let mut bot_w: Vec<f64> = bottom.iter().map(|r| r.words as f64).collect();

    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for r in top {
        *counts.entry(r.formula.clone()).or_insert(0) += 1;
    }
    let mut top_formulas: Vec<(String, usize)> = counts.into_iter().collect();
    top_formulas.sort_by(|a, b| b.1.cmp(&a.1));

    let accounts = rows
        .iter()
        .map(|r| r.account.clone())
        .collect::<BTreeSet<_>>()
        .len();
    let unclassified = rows.iter().filter(|r| r.formula == "unclassified").count();

    Some(SwipeReport {
        baseline: if used_median {
            "account median".to_string()
        } else {
            "follower count".to_string()
        },
        n: rows.len(),
        accounts,
        reels: rows,
        top_formulas,
        top_hook_score: median(&mut top_hs).map(round1),
        bottom_hook_score: median(&mut bot_hs).map(round1),
        top_words: median(&mut top_w).map(round1),
        bottom_words: median(&mut bot_w).map(round1),
        unclassified,
    })
}

pub fn render(a: &SwipeReport) {
    let head = format!(
        "SWIPE FILE  ·  {} reels  ·  {} accounts  ·  baseline: {}",
        a.n, a.accounts, a.baseline
    );
    let width = head.chars().count().max(78);
    println!("\n{head}");
    println!("{}", "=".repeat(width));
    for r in &a.reels {
        let mult = r
            .outlier
            .map(|x| format!("{x:.1}x"))
            .unwrap_or_else(|| "   ?".to_string());
        let fid = r
            .formula_id
            .map(|id| format!("#{id:<2}"))
            .unwrap_or_else(|| "-  ".to_string());
        let fname: String = r.formula.chars().take(22).collect();
        let acct: String = r.account.chars().take(16).collect();
        let hsnip: String = r.hook.chars().take(96).collect();
        println!(
            "  {mult:>7}  hook {:>3.0}  {fid} {fname:<22} {acct:<16} {:>9}",
            r.hook_score,
            fmt_int_commas(r.views)
        );
        println!("           \"{hsnip}\"");
    }
    println!("{}", "-".repeat(width));
    println!("WHAT IS WORKING IN THIS BATCH");
    if !a.top_formulas.is_empty() {
        let s = a
            .top_formulas
            .iter()
            .take(4)
            .map(|(n, c)| format!("{n} x{c}"))
            .collect::<Vec<_>>()
            .join(", ");
        println!("  top third by outlier:  {s}");
    }
    if let (Some(t), Some(b)) = (a.top_hook_score, a.bottom_hook_score) {
        println!("  median hook score:     top {t:.0}  vs bottom {b:.0}");
    }
    if let (Some(t), Some(b)) = (a.top_words, a.bottom_words) {
        println!("  median hook length:    top {t} words  vs bottom {b} words");
    }
    println!(
        "  unclassified:          {} of {}. Read those by hand, they are where a formula you do not have yet is hiding.",
        a.unclassified, a.n
    );
    println!();
}

pub fn to_markdown(a: &SwipeReport) -> String {
    let mut lines = vec![
        "# Swipe file".to_string(),
        String::new(),
        format!(
            "{} reels across {} accounts. Ranked by multiple over {}.",
            a.n, a.accounts, a.baseline
        ),
        String::new(),
    ];
    for r in &a.reels {
        let mult = r
            .outlier
            .map(|x| format!("{x:.1}x"))
            .unwrap_or_else(|| "?".to_string());
        lines.push(format!("## {mult}  {}  ({})", r.formula, r.account));
        lines.push(format!(
            "- views: {}  baseline: {}",
            fmt_int_commas(r.views),
            fmt_int_commas(r.baseline)
        ));
        lines.push(format!("- hook score: {}  words: {}", r.hook_score, r.words));
        lines.push(format!("- hook: \"{}\"", r.hook));
        lines.push(String::new());
    }
    lines.join("\n") + "\n"
}
