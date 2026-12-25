mod beats;
mod caption;
mod common;
mod detect;
mod hookscore;
mod humanize;
mod swipe;

use std::fs;
use std::path::Path;
use std::process;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "ag-ig",
    version,
    about = "Fast single-binary Rust CLI for Instagram Reel hooks, beat sheets, caption linting, humanizing, detection, and outlier swipe files."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Score one or rank multiple Reel hooks on 5 heuristic properties.
    Hookscore {
        /// Hook file (one per line), or '-' for stdin
        #[arg(default_value = "-")]
        input: String,
        /// Score a single hook line directly
        #[arg(long)]
        hook: Option<String>,
        /// Emit JSON
        #[arg(long)]
        json: bool,
    },
    /// Time a Reel script into a beat sheet with pacing and loop flags.
    Beats {
        /// Script file, or '-' for stdin
        #[arg(default_value = "-")]
        input: String,
        /// Speaking rate in words per minute
        #[arg(long, default_value_t = 165.0)]
        wpm: f64,
        /// Target duration in seconds
        #[arg(long)]
        target: Option<f64>,
        /// Emit JSON
        #[arg(long)]
        json: bool,
    },
    /// Lint an Instagram caption with 125-char feed preview and 5-hashtag cap.
    Caption {
        /// Caption file, or '-' for stdin
        #[arg(default_value = "-")]
        input: String,
        /// Characters visible before '... more'
        #[arg(long, default_value_t = 125)]
        truncate: usize,
        /// Comma-separated search keywords
        #[arg(long, default_value = "")]
        keywords: String,
        /// Emit JSON
        #[arg(long)]
        json: bool,
    },
    /// Strip invisible chars, smart typography, and slop lexicon words.
    Humanize {
        /// Draft file, or '-' for stdin
        #[arg(default_value = "-")]
        input: String,
        /// Write cleaned text to file instead of stdout
        #[arg(short, long)]
        out: Option<String>,
        /// Print humanize report to stderr
        #[arg(long)]
        report: bool,
        /// Emit {text, report} as JSON
        #[arg(long)]
        json: bool,
        /// Custom slop.json path
        #[arg(long)]
        lexicon: Option<String>,
    },
    /// Score how machine-written a draft looks on 5 local heuristics.
    Detect {
        /// Draft file, or '-' for stdin
        #[arg(default_value = "-")]
        input: String,
        /// Optional second file to compare before/after delta
        compare: Option<String>,
        /// Emit JSON
        #[arg(long)]
        json: bool,
        /// Custom slop.json path
        #[arg(long)]
        lexicon: Option<String>,
    },
    /// Rank collected reels TSV by outlier multiple and classify hook formulas.
    Swipe {
        /// TSV file, or '-' for stdin
        #[arg(default_value = "-")]
        input: String,
        /// Custom hooks.json path
        #[arg(long)]
        hooks: Option<String>,
        /// Also write markdown swipe file to this path
        #[arg(long)]
        out: Option<String>,
        /// Emit JSON
        #[arg(long)]
        json: bool,
    },
}

fn die(msg: &str) -> ! {
    eprintln!("error: {msg}");
    process::exit(2);
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Hookscore { input, hook, json } => {
            let lines: Vec<String> = if let Some(h) = hook {
                vec![h]
            } else {
                let raw = common::read_input(&input).unwrap_or_else(|e| die(&e.to_string()));
                raw.lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty() && !l.starts_with('#'))
                    .map(str::to_string)
                    .collect()
            };
            if lines.is_empty() {
                die("no hooks provided");
            }
            let mut reports: Vec<_> = lines.iter().map(|l| hookscore::score_hook(l)).collect();
            if reports.len() == 1 {
                let r = &reports[0];
                if json {
                    println!("{}", serde_json::to_string_pretty(r).unwrap());
                } else {
                    hookscore::render_one(r);
                }
                process::exit(if r.verdict == "STRONG" { 0 } else { 1 });
            } else {
                reports.sort_by(|a, b| {
                    b.score
                        .partial_cmp(&a.score)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                if json {
                    println!("{}", serde_json::to_string_pretty(&reports).unwrap());
                } else {
                    hookscore::render_table(&reports);
                }
                process::exit(if reports[0].score >= 50.0 { 0 } else { 1 });
            }
        }
        Commands::Beats {
            input,
            wpm,
            target,
            json,
        } => {
            let raw = common::read_input(&input).unwrap_or_else(|e| die(&e.to_string()));
            let Some(rep) = beats::analyse(&raw, wpm, target) else {
                die("empty script");
            };
            if json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                beats::render(&rep);
            }
        }
        Commands::Caption {
            input,
            truncate,
            keywords,
            json,
        } => {
            let raw = common::read_input(&input).unwrap_or_else(|e| die(&e.to_string()));
            let kws: Vec<String> = keywords
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let rep = caption::analyse(&raw, truncate, &kws);
            if json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                caption::render(&rep);
            }
            process::exit(if rep.verdict == "READY" { 0 } else { 1 });
        }
        Commands::Humanize {
            input,
            out,
            report,
            json,
            lexicon,
        } => {
            let raw = common::read_input(&input).unwrap_or_else(|e| die(&e.to_string()));
            let lex = common::load_lexicon(lexicon.as_deref()).unwrap_or_else(|e| die(&e));
            let (clean, rep) = humanize::humanize(&raw, &lex);
            if json {
                let payload = serde_json::json!({ "text": clean, "report": rep });
                println!("{}", serde_json::to_string_pretty(&payload).unwrap());
                return;
            }
            if let Some(path) = out {
                fs::write(&path, &clean).unwrap_or_else(|e| die(&e.to_string()));
                eprintln!("wrote {path}");
            } else {
                print!("{clean}");
            }
            if report {
                humanize::render_report(&rep);
            }
        }
        Commands::Detect {
            input,
            compare,
            json,
            lexicon,
        } => {
            let lex = common::load_lexicon(lexicon.as_deref()).unwrap_or_else(|e| die(&e));
            let text_a = common::read_input(&input).unwrap_or_else(|e| die(&e.to_string()));
            let rep_a = detect::run(&input, &text_a, &lex);
            if let Some(cmp_path) = compare {
                let text_b = common::read_input(&cmp_path).unwrap_or_else(|e| die(&e.to_string()));
                let rep_b = detect::run(&cmp_path, &text_b, &lex);
                if json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&vec![&rep_a, &rep_b]).unwrap()
                    );
                    return;
                }
                let la = Path::new(&input).file_name().and_then(|s| s.to_str());
                let lb = Path::new(&cmp_path).file_name().and_then(|s| s.to_str());
                detect::render(&rep_a, la);
                detect::render(&rep_b, lb);
                let delta = rep_b.human_score - rep_a.human_score;
                println!(
                    "  {:.1} {}  ->  {:.1} {}   ({delta:+.1})\n",
                    rep_a.human_score, rep_a.verdict, rep_b.human_score, rep_b.verdict
                );
                process::exit(if rep_b.verdict == "PASS" { 0 } else { 1 });
            } else {
                if json {
                    println!("{}", serde_json::to_string_pretty(&rep_a).unwrap());
                    return;
                }
                detect::render(&rep_a, None);
                process::exit(if rep_a.verdict == "PASS" { 0 } else { 1 });
            }
        }
        Commands::Swipe {
            input,
            hooks,
            out,
            json,
        } => {
            let raw = common::read_input(&input).unwrap_or_else(|e| die(&e.to_string()));
            let hf = common::load_hooks(hooks.as_deref()).unwrap_or_else(|e| die(&e));
            let Some(rep) = swipe::analyse(&raw, &hf) else {
                die("no usable rows. Need a tab-separated file with at least views and hook.");
            };
            if json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                swipe::render(&rep);
            }
            if let Some(p) = out {
                if let Some(parent) = Path::new(&p).parent() {
                    if !parent.as_os_str().is_empty() {
                        fs::create_dir_all(parent).unwrap_or_else(|e| die(&e.to_string()));
                    }
                }
                fs::write(&p, swipe::to_markdown(&rep)).unwrap_or_else(|e| die(&e.to_string()));
                eprintln!("wrote {p}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hookscore_strong_vs_weak() {
        let strong = hookscore::score_hook("Stop using AI like a 2024 chatbot before 2027 starts.");
        assert_eq!(strong.verdict, "STRONG");
        assert!((strong.score - 94.8).abs() < 0.2, "got {}", strong.score);

        let weak = hookscore::score_hook("Hey guys, today I wanted to talk about content strategy");
        assert_eq!(weak.verdict, "WEAK");
        assert!(!weak.dealbreakers.is_empty());
    }

    #[test]
    fn beats_detects_loop() {
        let script = "Nobody tells you AI stops chatting in 2027.\nIt acts alone.\nIn 2027, AI acts alone.";
        let rep = beats::analyse(script, 165.0, Some(10.0)).unwrap();
        assert_eq!(rep.beats.len(), 3);
        assert!(rep.notes.iter().any(|n| n.starts_with("Loops:")));
    }

    #[test]
    fn caption_enforces_five_hashtag_cap() {
        let bad = "Comment AGENTS for the 2027 checklist.\n#a #b #c #d #e #f";
        let rep = caption::analyse(bad, 125, &[]);
        assert_eq!(rep.verdict, "FIX");
        assert!(rep.checks.iter().any(|c| c.check == "HASHTAGS" && c.status == "FAIL"));
    }

    #[test]
    fn humanize_and_detect_strip_slop_and_invisible() {
        let lex = common::load_lexicon(None).unwrap();
        let dirty = "Stop scrolling\u{200B} — here’s a game-changing tip for 2027! Follow for more.";
        let (clean, rep) = humanize::humanize(dirty, &lex);
        assert!(!clean.contains('\u{200B}'));
        assert!(!clean.contains('—'));
        assert!(!clean.to_lowercase().contains("stop scrolling"));
        assert!(!rep.invisible.is_empty());
        assert!(!rep.typographic.is_empty());
        assert!(!rep.lexical.is_empty());

        let before = detect::run("before", dirty, &lex);
        let after = detect::run("after", &clean, &lex);
        assert!(after.human_score > before.human_score);
    }

    #[test]
    fn swipe_ranks_by_outlier_and_classifies() {
        let hf = common::load_hooks(None).unwrap();
        let tsv = "account\tmedian\tviews\thook\n@big\t100000\t150000\tin this video I talk\n@small\t2000\t100000\tnobody tells you your first 30 reels flop\n";
        let rep = swipe::analyse(tsv, &hf).unwrap();
        assert_eq!(rep.reels[0].account, "@small");
        assert_eq!(rep.reels[0].outlier, Some(50.0));
        assert_eq!(rep.reels[0].formula, "Nobody Tells You");
        assert_eq!(rep.baseline, "account median");
    }
}
