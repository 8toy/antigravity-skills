use std::collections::BTreeSet;

use regex::Regex;
use serde::Serialize;

use crate::common::{count_concrete_markers, fmt_token_commas, round2, strip_thousands_commas, tc};

const HOOK_WINDOW: f64 = 3.0;
const MAX_BEAT: f64 = 4.0;
const ABSTRACT_RUN: usize = 3;

const STOPWORDS: &[&str] = &[
    "the", "a", "an", "and", "or", "but", "if", "of", "to", "in", "on", "for", "with", "that",
    "this", "it", "is", "are", "was", "were", "be", "been", "you", "your", "i", "my", "me", "we",
    "our", "they", "them", "he", "she", "so", "just", "not", "no", "do", "did", "does", "have",
    "has", "had", "will", "can", "at", "as", "by", "from", "out", "up", "off", "one", "all",
];

#[derive(Debug, Clone, Serialize)]
pub struct BeatRow {
    pub n: usize,
    pub start: f64,
    pub dur: f64,
    pub words: usize,
    pub text: String,
    pub concrete: usize,
    pub label: String,
    pub flags: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BeatsReport {
    pub wpm: f64,
    pub target: Option<f64>,
    pub total_seconds: f64,
    pub total_words: usize,
    pub beats: Vec<BeatRow>,
    pub notes: Vec<String>,
}

fn words(text: &str) -> Vec<String> {
    let re = Regex::new(r"[A-Za-z0-9$%'’-]+").unwrap();
    let norm = strip_thousands_commas(text);
    re.find_iter(&norm).map(|m| m.as_str().to_string()).collect()
}

fn split_beats(raw: &str, wps: f64) -> Vec<String> {
    let sent_re = Regex::new(r"[^.!?]+[.!?]*").unwrap();
    let mut beats = Vec::new();
    for line in raw.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if (words(line).len() as f64) / wps <= MAX_BEAT * 1.5 {
            beats.push(line.to_string());
            continue;
        }
        let mut buf = String::new();
        for m in sent_re.find_iter(line) {
            let part = m.as_str().trim();
            if part.is_empty() {
                continue;
            }
            let cand = if buf.is_empty() {
                part.to_string()
            } else {
                format!("{buf} {part}")
            };
            if !buf.is_empty() && (words(&cand).len() as f64) / wps > MAX_BEAT {
                beats.push(buf);
                buf = part.to_string();
            } else {
                buf = cand;
            }
        }
        if !buf.is_empty() {
            beats.push(buf);
        }
    }
    beats
}

pub fn analyse(raw: &str, wpm: f64, target: Option<f64>) -> Option<BeatsReport> {
    let wps = wpm / 60.0;
    let beats = split_beats(raw, wps);
    if beats.is_empty() {
        return None;
    }

    let mut rows = Vec::with_capacity(beats.len());
    let mut clock = 0.0;
    let mut total_words = 0usize;
    for (i, text) in beats.into_iter().enumerate() {
        let n = words(&text).len();
        let dur = n as f64 / wps;
        total_words += n;
        rows.push(BeatRow {
            n: i + 1,
            start: round2(clock),
            dur: round2(dur),
            words: n,
            concrete: count_concrete_markers(&text),
            text,
            label: String::new(),
            flags: Vec::new(),
        });
        clock += dur;
    }
    let total = clock;

    for r in &mut rows {
        if r.n == 1 || r.start + r.dur <= HOOK_WINDOW {
            r.label = "HOOK".to_string();
        }
    }
    if let Some(last) = rows.last_mut() {
        last.label = if last.label != "HOOK" {
            "CTA".to_string()
        } else {
            "HOOK/CTA".to_string()
        };
    }
    let half = total / 2.0;
    for r in &mut rows {
        if r.label.is_empty() && r.start <= half && half < r.start + r.dur {
            r.label = "MID".to_string();
        }
    }

    let mut notes = Vec::new();
    if rows[0].dur > HOOK_WINDOW {
        let first_dur = rows[0].dur;
        rows[0].flags.push(format!(
            "hook runs {first_dur:.1}s, past the {HOOK_WINDOW:.0}s mark"
        ));
        notes.push(format!(
            "Beat 1 takes {first_dur:.1}s to say. Cut it to {} words or fewer, or the hook lands after the decision has been made.",
            (HOOK_WINDOW * wps) as usize
        ));
    }
    if rows[0].concrete == 0 {
        notes.push(
            "Beat 1 has no number and no name in it. Hooks without something checkable are the ones that get scrolled."
                .to_string(),
        );
    }

    let mut long_beats = Vec::new();
    for r in &mut rows {
        if r.dur > MAX_BEAT {
            r.flags.push(format!("{:.1}s on one beat", r.dur));
            long_beats.push(r.n.to_string());
        }
    }
    if !long_beats.is_empty() {
        notes.push(format!(
            "Beat(s) {} run past {:.0}s. Either split the line or change what is on screen inside it. A static frame is where people leave.",
            long_beats.join(", "),
            MAX_BEAT
        ));
    }

    let mut run = 0usize;
    let mut start: Option<usize> = None;
    for r in &rows {
        if r.concrete == 0 {
            run += 1;
            if start.is_none() {
                start = Some(r.n);
            }
            if run == ABSTRACT_RUN {
                notes.push(format!(
                    "Beats {}-{} have nothing concrete in them. Put a number, a name or a price in one of them.",
                    start.unwrap(),
                    r.n
                ));
            }
        } else {
            run = 0;
            start = None;
        }
    }

    let first_set: BTreeSet<String> = words(&rows[0].text)
        .into_iter()
        .map(|w| w.to_lowercase())
        .filter(|w| !STOPWORDS.contains(&w.as_str()))
        .collect();
    let last_set: BTreeSet<String> = words(&rows.last().unwrap().text)
        .into_iter()
        .map(|w| w.to_lowercase())
        .filter(|w| !STOPWORDS.contains(&w.as_str()))
        .collect();
    let loop_words: Vec<String> = first_set
        .intersection(&last_set)
        .take(3)
        .map(|w| fmt_token_commas(w))
        .collect();
    if !loop_words.is_empty() {
        notes.push(format!(
            "Loops: the last beat repeats \"{}\" from the hook. Second watches are free reach.",
            loop_words.join(", ")
        ));
    } else {
        notes.push(
            "No loop. The last beat shares no word with the hook, so the video ends flat. Echoing one word from beat 1 is the cheapest replay you get."
                .to_string(),
        );
    }

    if let Some(tgt) = target {
        let delta = total - tgt;
        if delta.abs() <= tgt * 0.1 {
            notes.push(format!("Length is on target ({total:.1}s against {tgt}s)."));
        } else if delta > 0.0 {
            notes.push(format!(
                "{delta:.1}s over target. Cut about {} words.",
                (delta * wps) as usize
            ));
        } else {
            notes.push(format!(
                "{:.1}s under target. Either add {} words or shoot it short. Short is usually right.",
                -delta,
                (-delta * wps) as usize
            ));
        }
    }

    Some(BeatsReport {
        wpm,
        target,
        total_seconds: round2(total),
        total_words,
        beats: rows,
        notes,
    })
}

pub fn render(a: &BeatsReport) {
    let mut head = format!(
        "BEAT SHEET  ·  {} words  ·  ~{:.1}s at {} wpm",
        a.total_words, a.total_seconds, a.wpm
    );
    if let Some(t) = a.target {
        head.push_str(&format!("  ·  target {t}s"));
    }
    let width = head.chars().count().max(72);
    println!("\n{head}");
    println!("{}", "=".repeat(width));
    for r in &a.beats {
        println!(
            "  {}  {:4.1}s  {:<8}{}",
            tc(r.start),
            r.dur,
            r.label,
            r.text
        );
        for f in &r.flags {
            println!("  {:>6}  {:>5}  {:<8}^ {f}", "", "", "");
        }
    }
    println!("{}", "-".repeat(width));
    for n in &a.notes {
        println!("  - {n}");
    }
    println!();
}
