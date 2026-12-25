use std::collections::{BTreeMap, BTreeSet};

use regex::Regex;
use serde::Serialize;
use unicode_general_category::{get_general_category, GeneralCategory};

use crate::common::{
    bar, build_phrase_regex, clamp, find_proper_mid_sentence, mean, pstdev, round1, scale, Lexicon,
};

const CHECKS: [&str; 5] = [
    "BURSTINESS",
    "SPECIFICITY",
    "SLOP DENSITY",
    "FINGERPRINT",
    "VOICE",
];

#[derive(Debug, Clone, Serialize)]
pub struct DetectCheck {
    pub score: f64,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DetectReport {
    pub source: String,
    pub checks: BTreeMap<String, DetectCheck>,
    pub human_score: f64,
    pub verdict: String,
}

fn words(text: &str) -> Vec<String> {
    Regex::new(r"[A-Za-z']+")
        .unwrap()
        .find_iter(text)
        .map(|m| m.as_str().to_string())
        .collect()
}

pub fn run(source: &str, text: &str, lex: &Lexicon) -> DetectReport {
    // BURSTINESS
    let sent_re = Regex::new(r"[^.!?\n]+[.!?]*").unwrap();
    let lens: Vec<f64> = sent_re
        .find_iter(text)
        .map(|m| m.as_str().split_whitespace().count())
        .filter(|&n| n > 2)
        .map(|n| n as f64)
        .collect();
    let burst = if lens.len() < 4 {
        (50.0, "too short to judge".to_string())
    } else {
        let m = mean(&lens);
        let cv = if m > 0.0 { pstdev(&lens) / m } else { 0.0 };
        (
            scale(cv, 0.70, 0.22),
            format!("variation {cv:.2} across {} sentences (want 0.55+)", lens.len()),
        )
    };

    // SPECIFICITY
    let w = words(text);
    let spec = if w.len() < 25 {
        (50.0, "too short to judge".to_string())
    } else {
        let per100 = 100.0 / w.len() as f64;
        let num_re = Regex::new(r"\b\d[\d,.]*%?\b|\$\d").unwrap();
        let nums = num_re.find_iter(text).count();
        let props: BTreeSet<String> = find_proper_mid_sentence(text).into_iter().collect();
        let hits = nums + props.len();
        let density = hits as f64 * per100;
        (
            scale(density, 6.0, 0.5),
            format!("{hits} concrete markers, {density:.1} per 100 words (want 4+)"),
        )
    };

    // SLOP DENSITY
    let slop = if w.is_empty() {
        (50.0, "empty".to_string())
    } else {
        let mut hits = 0usize;
        let mut found = Vec::new();
        for entry in lex.words.iter().chain(lex.phrases.iter()) {
            let pat = build_phrase_regex(&entry.find);
            let n = pat.find_iter(text).count();
            if n > 0 {
                hits += n;
                found.push(entry.find.clone());
            }
        }
        let density = hits as f64 * 100.0 / w.len() as f64;
        let mut detail = format!("{hits} stock terms, {density:.1} per 100 words");
        if !found.is_empty() {
            found.sort();
            let sample = found.iter().take(4).cloned().collect::<Vec<_>>().join(", ");
            let ell = if found.len() > 4 { ", ..." } else { "" };
            detail.push_str(&format!(" ({sample}{ell})"));
        }
        (scale(density, 0.0, 4.0), detail)
    };

    // FINGERPRINT
    let invisible = text
        .chars()
        .filter(|&c| get_general_category(c) == GeneralCategory::Format)
        .count();
    let em = text.matches('—').count();
    let curly = text
        .chars()
        .filter(|c| matches!(c, '‘' | '’' | '“' | '”'))
        .count();
    let ellip = text.matches('…').count();
    let nbsp = text
        .chars()
        .filter(|c| matches!(c, '\u{00A0}' | '\u{202F}' | '\u{2009}'))
        .count();
    let total = invisible * 4 + em * 2 + curly + ellip + nbsp;
    let per1k = total as f64 * 1000.0 / text.chars().count().max(1) as f64;
    let fp = (
        scale(per1k, 0.0, 12.0),
        format!("{invisible} invisible, {em} em dash, {curly} curly quote, {ellip} ellipsis, {nbsp} hard space"),
    );

    // VOICE
    let voice = if w.len() < 25 {
        (50.0, "too short to judge".to_string())
    } else {
        let per100 = 100.0 / w.len() as f64;
        let c_re = Regex::new(r"(?i)\b\w+'(?:s|t|re|ve|ll|d|m)\b").unwrap();
        let p_re = Regex::new(r"(?i)\b(i|me|my|mine|we|us|our|you|your)\b").unwrap();
        let contractions = c_re.find_iter(text).count() as f64 * per100;
        let person = p_re.find_iter(text).count() as f64 * per100;
        let mut tells = 0usize;
        let mut names = Vec::new();
        for s in &lex.structures {
            if let Ok(re) = Regex::new(&format!("(?m){}", s.regex)) {
                let n = re.find_iter(text).count();
                if n > 0 {
                    tells += n;
                    names.push(s.id.clone());
                }
            }
        }
        let b_re = Regex::new(r"(?m)^\s*[-*•]\s+(.+)$").unwrap();
        let bullets: Vec<f64> = b_re
            .captures_iter(text)
            .map(|c| c[1].split_whitespace().count() as f64)
            .collect();
        let uniform = bullets.len() >= 3 && pstdev(&bullets) < 1.6;
        let mut sc = scale(contractions, 3.0, 0.0) * 0.35
            + scale(person, 8.0, 1.0) * 0.35
            + clamp(100.0 - tells as f64 * 22.0) * 0.30;
        if uniform {
            sc -= 12.0;
            names.push("uniform-bullets".to_string());
        }
        let mut detail = format!(
            "{contractions:.1} contractions, {person:.1} personal pronouns per 100 words, {tells} structural tell(s)"
        );
        if !names.is_empty() {
            detail.push_str(&format!(
                " [{}]",
                names.iter().take(4).cloned().collect::<Vec<_>>().join(", ")
            ));
        }
        (clamp(sc), detail)
    };

    let raw_scores = [burst.0, spec.0, slop.0, fp.0, voice.0];
    let min_s = raw_scores.iter().copied().fold(f64::INFINITY, f64::min);
    let overall = mean(&raw_scores) * 0.6 + min_s * 0.4;
    let verdict = if overall >= 70.0 && min_s >= 55.0 {
        "PASS"
    } else if overall >= 50.0 {
        "REVIEW"
    } else {
        "FLAGGED"
    };

    let mut checks = BTreeMap::new();
    checks.insert("BURSTINESS".into(), DetectCheck { score: round1(burst.0), detail: burst.1 });
    checks.insert("SPECIFICITY".into(), DetectCheck { score: round1(spec.0), detail: spec.1 });
    checks.insert("SLOP DENSITY".into(), DetectCheck { score: round1(slop.0), detail: slop.1 });
    checks.insert("FINGERPRINT".into(), DetectCheck { score: round1(fp.0), detail: fp.1 });
    checks.insert("VOICE".into(), DetectCheck { score: round1(voice.0), detail: voice.1 });

    DetectReport {
        source: source.to_string(),
        checks,
        human_score: round1(overall),
        verdict: verdict.to_string(),
    }
}

pub fn render(r: &DetectReport, label: Option<&str>) {
    let title = match label {
        Some(l) => format!("AI DETECTION PANEL  -  {l}"),
        None => "AI DETECTION PANEL".to_string(),
    };
    println!("\n{title}");
    println!("{}", "=".repeat(title.len().max(62)));
    for name in CHECKS {
        let c = &r.checks[name];
        println!("  {name:<13} {} {:5.1}", bar(c.score, 24), c.score);
        println!("  {:<13} {}", "", c.detail);
    }
    println!("{}", "-".repeat(62));
    println!(
        "  {:<13} {} {:5.1}   {}",
        "HUMAN SCORE",
        bar(r.human_score, 24),
        r.human_score,
        r.verdict
    );
    if r.verdict != "PASS" {
        let weakest = CHECKS
            .iter()
            .min_by(|a, b| {
                r.checks[**a]
                    .score
                    .partial_cmp(&r.checks[**b].score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap();
        println!("\n  Weakest signal: {weakest}. Fix that first.");
    }
    println!();
}
