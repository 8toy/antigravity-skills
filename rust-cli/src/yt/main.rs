use clap::{Parser, Subcommand};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process;

const HOOKS_JSON: &str = include_str!("hooks.json");

#[derive(Parser)]
#[command(
    name = "ag-yt",
    version,
    about = "Fast standalone Rust CLI for youtube-skills: hookscore (21 formulas) and title+thumbnail pairing linter."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Score a YouTube hook (5-property panel + 21-formula classifier)
    Hookscore {
        /// File containing one hook per line (ranked)
        file: Option<PathBuf>,
        /// Score a single inline hook
        #[arg(long)]
        hook: Option<String>,
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// Lint a YouTube title and thumbnail pairing
    Title {
        /// File containing one title per line (ranked)
        file: Option<PathBuf>,
        /// Single title to lint
        #[arg(long)]
        title: Option<String>,
        /// Thumbnail text paired with the title
        #[arg(long)]
        thumb: Option<String>,
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
}

#[derive(Deserialize)]
struct HooksFile {
    hooks: Vec<Formula>,
}

#[derive(Deserialize)]
struct Formula {
    name: String,
    #[serde(rename = "match")]
    patterns: Vec<String>,
}

#[derive(Serialize)]
struct HookProps {
    #[serde(rename = "SPECIFICITY")]
    specificity: i32,
    #[serde(rename = "ADDRESS")]
    address: i32,
    #[serde(rename = "STAKES")]
    stakes: i32,
    #[serde(rename = "CURIOSITY")]
    curiosity: i32,
    #[serde(rename = "BREVITY")]
    brevity: i32,
}

#[derive(Serialize)]
struct HookResult {
    hook: String,
    properties: HookProps,
    verdict: i32,
    band: String,
    formula: String,
    #[serde(skip_serializing)]
    matched: usize,
}

#[derive(Serialize)]
struct TitleResult {
    title: String,
    chars: usize,
    score: i32,
    issues: Vec<(String, String)>,
    good: Vec<String>,
}

fn hook_words(t: &str) -> Vec<String> {
    let re = Regex::new(r"[a-z0-9'%$.]+").unwrap();
    let lower = t.to_lowercase();
    re.find_iter(&lower).map(|m| m.as_str().to_string()).collect()
}

fn title_words(t: &str) -> Vec<String> {
    let re = Regex::new(r"[a-z0-9']+").unwrap();
    let lower = t.to_lowercase();
    re.find_iter(&lower).map(|m| m.as_str().to_string()).collect()
}

fn clamp_100(v: i32) -> i32 {
    v.clamp(0, 100)
}

fn band(v: i32) -> &'static str {
    if v >= 72 {
        "STRONG"
    } else if v >= 55 {
        "WORKABLE"
    } else {
        "WEAK"
    }
}

fn fix_tip(prop: &str) -> &'static str {
    match prop {
        "SPECIFICITY" => "swap one adjective for a number, a name or a date",
        "ADDRESS" => "say 'you' in the first six words",
        "STAKES" => "name what it costs them to keep doing it the current way",
        "CURIOSITY" => "cut the half of the sentence that answers itself",
        "BREVITY" => "9 to 24 words. Read it out loud and stop where you run out of breath",
        _ => "",
    }
}

fn score_hook(t: &str, formulas: &[Formula]) -> HookResult {
    let filler = [
        "basically", "actually", "literally", "just", "really", "very", "so", "kind", "sort",
        "like", "guys", "hey", "welcome", "today", "video", "subscribe", "channel",
    ];
    let vague = [
        "amazing", "incredible", "insane", "crazy", "huge", "massive", "game", "changer",
        "secret", "powerful", "ultimate", "best", "revolutionary", "mind", "blowing",
        "unbelievable",
    ];
    let re_concrete = Regex::new(
        r"(?i)\b(\d[\d,.]*\s?(%|k|m|x|s|m|h)?|\$\d|\d+\s?(second|minute|hour|day|week|month|year)s?)\b",
    )
    .unwrap();
    let re_you = Regex::new(r"(?i)\b(you|your|you're|youre|yourself)\b").unwrap();
    let re_stake = Regex::new(
        r"(?i)\b(lose|lost|wasting|waste|quit|fail|broke|cost|risk|before|stop|never|die|dying|dead)\b",
    )
    .unwrap();
    let re_curiosity =
        Regex::new(r"(?i)\b(why|how|what|which|until|before|but|nobody|almost|except|reason|actually)\b")
            .unwrap();
    let re_closed = Regex::new(r"(?i)\b(because|so that|which means)\b").unwrap();

    let w = hook_words(t);
    let specificity = if w.is_empty() {
        0
    } else {
        let nums = re_concrete.find_iter(t).count() as i32;
        let v_cnt = w.iter().filter(|x| vague.contains(&x.as_str())).count() as i32;
        let f_cnt = w.iter().filter(|x| filler.contains(&x.as_str())).count() as i32;
        let proper_cnt = t
            .split_whitespace()
            .skip(1)
            .filter(|x| x.chars().next().map(|c| c.is_uppercase()).unwrap_or(false))
            .count() as i32;
        clamp_100(34 + nums * 22 - v_cnt * 16 - f_cnt * 5 + (proper_cnt * 6).min(18))
    };

    let you_cnt = re_you.find_iter(t).count() as i32;
    let first6: String = t.split_whitespace().take(6).collect::<Vec<_>>().join(" ");
    let first_bonus = if re_you.is_match(&first6) { 30 } else { 0 };
    let address = clamp_100(26 + you_cnt * 20 + first_bonus);

    let stake_cnt = re_stake.find_iter(t).count() as i32;
    let stakes = clamp_100(22 + stake_cnt * 26 + if re_concrete.is_match(t) { 14 } else { 0 });

    let cur_cnt = re_curiosity.find_iter(t).count() as i32;
    let q_bonus = if t.trim().ends_with('?') { 18 } else { 0 };
    let closed_pen = if re_closed.is_match(t) { -18 } else { 0 };
    let curiosity = clamp_100(24 + cur_cnt * 17 + q_bonus + closed_pen);

    let wn = w.len() as i32;
    let brevity = if wn == 0 {
        0
    } else if (9..=24).contains(&wn) {
        100
    } else if wn < 9 {
        (100 - (9 - wn) * 11).max(30)
    } else {
        (100 - (wn - 24) * 7).max(10)
    };

    let vals = [specificity, address, stakes, curiosity, brevity];
    let mean = vals.iter().sum::<i32>() as f64 / vals.len() as f64;
    let min_v = *vals.iter().min().unwrap();
    let verdict = (0.6 * mean + 0.4 * (min_v as f64)).round() as i32;

    let mut pat_owner: Vec<usize> = Vec::new();
    let mut pat_strs: Vec<String> = Vec::new();
    for (idx, f) in formulas.iter().enumerate() {
        for p in &f.patterns {
            pat_strs.push(format!("(?i){p}"));
            pat_owner.push(idx);
        }
    }
    let mut formula_hits = vec![0usize; formulas.len()];
    if let Ok(set) = regex::RegexSet::new(&pat_strs) {
        for m in set.matches(t) {
            formula_hits[pat_owner[m]] += 1;
        }
    } else {
        for (idx, f) in formulas.iter().enumerate() {
            for p in &f.patterns {
                let pat = format!("(?i){p}");
                if Regex::new(&pat).map(|r| r.is_match(t)).unwrap_or(false) {
                    formula_hits[idx] += 1;
                }
            }
        }
    }
    let mut best_name = "Unclassified".to_string();
    let mut best_hits = 0usize;
    for (idx, f) in formulas.iter().enumerate() {
        if formula_hits[idx] > best_hits {
            best_hits = formula_hits[idx];
            best_name = f.name.clone();
        }
    }

    HookResult {
        hook: t.trim().to_string(),
        properties: HookProps {
            specificity,
            address,
            stakes,
            curiosity,
            brevity,
        },
        verdict,
        band: band(verdict).to_string(),
        formula: best_name,
        matched: best_hits,
    }
}

fn check_title(title: &str, thumb: Option<&str>) -> TitleResult {
    const DESKTOP: usize = 60;
    const MOBILE: usize = 40;
    const HARD: usize = 100;
    let vague = [
        "amazing", "incredible", "insane", "crazy", "huge", "massive", "ultimate", "best",
        "powerful", "secret", "revolutionary", "mindblowing", "epic", "perfect", "complete",
        "everything",
    ];
    let stop: BTreeSet<&'static str> = [
        "the", "a", "an", "of", "for", "to", "in", "on", "and", "or", "is", "are", "with",
        "your", "you", "my", "i", "this", "that", "it", "how", "what", "why",
    ]
    .into_iter()
    .collect();

    let t = title.trim();
    let n = t.chars().count();
    let mut issues: Vec<(String, String)> = Vec::new();
    let mut good: Vec<String> = Vec::new();

    if n > HARD {
        issues.push(("length".into(), format!("{n} characters - YouTube's hard limit is {HARD}")));
    } else if n > DESKTOP {
        issues.push(("length".into(), format!("{n} characters - desktop search cuts near {DESKTOP}")));
    } else {
        good.push(format!("{n} characters, inside the {DESKTOP}-character desktop cut"));
    }

    if n > MOBILE {
        let prefix: String = t.chars().take(MOBILE).collect();
        let head = prefix
            .rsplit_once(' ')
            .map(|(a, _)| a.to_string())
            .unwrap_or(prefix);
        issues.push((
            "mobile".into(),
            format!("a mobile feed shows about \"{head}...\" - check the subject survives"),
        ));
    }

    let caps: Vec<&str> = t
        .split_whitespace()
        .filter(|w| w.chars().count() > 2 && w.chars().filter(|c| c.is_alphabetic()).count() > 0 && w.chars().all(|c| !c.is_lowercase()))
        .collect();
    if caps.len() > 2 {
        issues.push((
            "shouting".into(),
            format!("{} all-caps words - two is the ceiling before it reads as spam", caps.len()),
        ));
    } else if !caps.is_empty() {
        good.push(format!("{} all-caps word for emphasis", caps.len()));
    }

    let tw_all = title_words(t);
    let mut v_found: BTreeSet<String> = BTreeSet::new();
    for w in &tw_all {
        if vague.contains(&w.as_str()) {
            v_found.insert(w.clone());
        }
    }
    if !v_found.is_empty() {
        let joined = v_found.into_iter().collect::<Vec<_>>().join(", ");
        issues.push(("vague".into(), format!("{joined} - swap for a number, a name or a date")));
    }

    let re_num = Regex::new(r"\d[\d,.]*%?").unwrap();
    let nums: Vec<&str> = re_num.find_iter(t).map(|m| m.as_str()).collect();
    if !nums.is_empty() {
        let preview = nums.into_iter().take(3).collect::<Vec<_>>().join(", ");
        good.push(format!("carries a concrete figure ({preview})"));
    } else {
        issues.push((
            "no-number".into(),
            "no number, date or name - the most reliable single fix".into(),
        ));
    }

    if t.ends_with('?') {
        good.push("open question in the title".into());
    }

    let front_ok = tw_all.iter().take(3).any(|w| !stop.contains(w.as_str()));
    if !front_ok {
        issues.push((
            "front-load".into(),
            "the first three words are all filler - move the subject forward".into(),
        ));
    }

    if let Some(th) = thumb {
        let tw: BTreeSet<String> = tw_all
            .iter()
            .filter(|w| !stop.contains(w.as_str()))
            .cloned()
            .collect();
        let hw_all = title_words(th);
        let hw: BTreeSet<String> = hw_all
            .iter()
            .filter(|w| !stop.contains(w.as_str()))
            .cloned()
            .collect();
        let shared: Vec<String> = tw.intersection(&hw).cloned().collect();
        if !shared.is_empty() {
            issues.push((
                "duplicate".into(),
                format!(
                    "thumbnail repeats the title on {} - the thumbnail should say what the title does not",
                    shared.join(", ")
                ),
            ));
        } else {
            good.push("thumbnail and title carry different words".into());
        }
        if hw_all.len() > 4 {
            issues.push((
                "thumb-length".into(),
                format!("{} words on the thumbnail - three is the ceiling at feed size", hw_all.len()),
            ));
        }
    }

    let score = clamp_100(100 - 14 * (issues.len() as i32) + 4 * (good.len() as i32));
    TitleResult {
        title: t.to_string(),
        chars: n,
        score,
        issues,
        good,
    }
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Hookscore { file, hook, json } => {
            let hf: HooksFile = serde_json::from_str(HOOKS_JSON).expect("embedded hooks.json valid");
            let lines: Vec<String> = if let Some(h) = hook {
                vec![h]
            } else if let Some(p) = file {
                match fs::read_to_string(&p) {
                    Ok(s) => s.lines().filter(|l| !l.trim().is_empty()).map(str::to_string).collect(),
                    Err(e) => {
                        eprintln!("Error reading {}: {e}", p.display());
                        process::exit(1);
                    }
                }
            } else {
                eprintln!("Provide --hook \"...\" or a hooks file path.");
                process::exit(1);
            };
            let mut out: Vec<HookResult> = lines.iter().map(|l| score_hook(l, &hf.hooks)).collect();
            out.sort_by(|a, b| b.verdict.cmp(&a.verdict));
            if json {
                println!("{}", serde_json::to_string_pretty(&out).unwrap());
                return;
            }
            for r in &out {
                println!("\n  {}", r.hook);
                let line_len = r.hook.chars().count().clamp(20, 72);
                println!("  {}", "-".repeat(line_len));
                let rows = [
                    ("SPECIFICITY", r.properties.specificity),
                    ("ADDRESS", r.properties.address),
                    ("STAKES", r.properties.stakes),
                    ("CURIOSITY", r.properties.curiosity),
                    ("BREVITY", r.properties.brevity),
                ];
                for (k, v) in rows {
                    println!("    {k:<12} {v:3}  {}", "#".repeat((v / 5) as usize));
                }
                println!("    {:<12} {:3}  {}", "VERDICT", r.verdict, r.band);
                if r.matched > 0 {
                    let sfx = if r.matched == 1 { "" } else { "s" };
                    println!("    formula      {}  ({} pattern{} matched)", r.formula, r.matched, sfx);
                } else {
                    println!(
                        "    formula      {}  (no formula matched - that is usually a summary, not a hook)",
                        r.formula
                    );
                }
                let (low_k, _) = rows.iter().min_by_key(|(_, v)| *v).unwrap();
                println!("    weakest      {low_k} - {}", fix_tip(low_k));
            }
            if out.len() > 1 {
                println!("\n  winner: {}  ({}, {})\n", out[0].hook, out[0].verdict, out[0].band);
            }
        }
        Commands::Title {
            file,
            title,
            thumb,
            json,
        } => {
            let lines: Vec<String> = if let Some(t) = title {
                vec![t]
            } else if let Some(p) = file {
                match fs::read_to_string(&p) {
                    Ok(s) => s.lines().filter(|l| !l.trim().is_empty()).map(str::to_string).collect(),
                    Err(e) => {
                        eprintln!("Error reading {}: {e}", p.display());
                        process::exit(1);
                    }
                }
            } else {
                eprintln!("Provide --title \"...\" or a titles file path.");
                process::exit(1);
            };
            let mut rows: Vec<TitleResult> = lines
                .iter()
                .map(|l| check_title(l, thumb.as_deref()))
                .collect();
            rows.sort_by(|a, b| b.score.cmp(&a.score));
            if json {
                println!("{}", serde_json::to_string_pretty(&rows).unwrap());
                return;
            }
            for r in &rows {
                println!("\n  \"{}\"", r.title);
                println!("  {} chars   score {}/100", r.chars, r.score);
                for (k, m) in &r.issues {
                    println!("    x  {k:<12} {m}");
                }
                for m in &r.good {
                    println!("    ok              {m}");
                }
            }
            println!();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hookscore_matches_python_parity() {
        let hf: HooksFile = serde_json::from_str(HOOKS_JSON).unwrap();
        assert_eq!(hf.hooks.len(), 21);
        let r = score_hook(
            "Wait until you see why 214,488 shell companies stayed hidden until one 2015 message cost $1,300,000,000.",
            &hf.hooks,
        );
        assert_eq!(r.properties.specificity, 100);
        assert_eq!(r.properties.address, 76);
        assert_eq!(r.properties.stakes, 62);
        assert_eq!(r.properties.curiosity, 75);
        assert_eq!(r.properties.brevity, 100);
        assert_eq!(r.verdict, 74);
        assert_eq!(r.band, "STRONG");
        assert_eq!(r.formula, "The Statistic");
    }

    #[test]
    fn hookscore_detects_warning_formula() {
        let hf: HooksFile = serde_json::from_str(HOOKS_JSON).unwrap();
        let r = score_hook(
            "Stop believing Einstein failed math before you see his 1896 report card.",
            &hf.hooks,
        );
        assert_eq!(r.formula, "The Warning");
        assert_eq!(r.matched, 2);
        assert_eq!(r.verdict, 57);
    }

    #[test]
    fn title_lint_flags_duplicate_words() {
        let r = check_title("The Panama Papers Split Verdict of 2026", Some("PANAMA VERDICT"));
        assert!(r.issues.iter().any(|(k, _)| k == "duplicate"));
        let clean = check_title("The Panama Papers Split Verdict of 2026", Some("28 FREE. $83M."));
        assert!(!clean.issues.iter().any(|(k, _)| k == "duplicate"));
        assert!(clean.score >= 95);
    }

    #[test]
    fn title_lint_mobile_and_vague() {
        let r = check_title(
            "An INSANE ULTIMATE Guide to Something Totally Amazing Without Any Numbers",
            None,
        );
        assert!(r.issues.iter().any(|(k, _)| k == "vague"));
        assert!(r.issues.iter().any(|(k, _)| k == "no-number"));
        assert!(r.issues.iter().any(|(k, _)| k == "mobile"));
    }
}
