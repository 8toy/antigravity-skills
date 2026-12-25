use regex::{Captures, Regex};
use serde::Serialize;
use unicode_general_category::{get_general_category, GeneralCategory};

use crate::common::{build_phrase_regex, mean, pstdev, Lexicon};

#[derive(Debug, Clone, Serialize)]
pub struct InvHit {
    pub name: String,
    pub count: usize,
    pub action: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TypoHit {
    pub name: String,
    pub count: usize,
    pub to: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LexHit {
    pub find: String,
    pub replace: String,
    pub count: usize,
    pub family: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StructHit {
    pub name: String,
    pub count: usize,
    pub fix: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HumanizeReport {
    pub invisible: Vec<InvHit>,
    pub typographic: Vec<TypoHit>,
    pub lexical: Vec<LexHit>,
    pub structures: Vec<StructHit>,
}

fn parse_cp(spec: &str) -> Result<(u32, u32), String> {
    if let Some((a, b)) = spec.split_once('-') {
        let sa = u32::from_str_radix(a.trim_start_matches("U+"), 16)
            .map_err(|e| format!("bad cp {a}: {e}"))?;
        let sb = u32::from_str_radix(b.trim_start_matches("U+"), 16)
            .map_err(|e| format!("bad cp {b}: {e}"))?;
        Ok((sa, sb))
    } else {
        let v = u32::from_str_radix(spec.trim_start_matches("U+"), 16)
            .map_err(|e| format!("bad cp {spec}: {e}"))?;
        Ok((v, v))
    }
}

fn protect_urls(text: &str) -> (String, Vec<String>) {
    let re = Regex::new(r"https?://\S+|www\.\S+|\S+@\S+\.\S+").unwrap();
    let mut found = Vec::new();
    let out = re
        .replace_all(text, |caps: &Captures| {
            let idx = found.len();
            found.push(caps[0].to_string());
            format!("\x00URL{idx}\x00")
        })
        .to_string();
    (out, found)
}

fn restore_urls(mut text: String, found: &[String]) -> String {
    for (i, u) in found.iter().enumerate() {
        text = text.replace(&format!("\x00URL{i}\x00"), u);
    }
    text
}

fn pass_invisible(mut text: String, lex: &Lexicon) -> (String, Vec<InvHit>) {
    let mut hits = Vec::new();
    for entry in &lex.invisible {
        let Ok((lo, hi)) = parse_cp(&entry.cp) else {
            continue;
        };
        let mut count = 0usize;
        let mut next = String::with_capacity(text.len());
        for ch in text.chars() {
            let c = ch as u32;
            if c >= lo && c <= hi {
                count += 1;
                if entry.action != "delete" {
                    next.push(' ');
                }
            } else {
                next.push(ch);
            }
        }
        if count > 0 {
            hits.push(InvHit {
                name: format!("{} {}", entry.cp, entry.name),
                count,
                action: entry.action.clone(),
            });
            text = next;
        }
    }
    let stray = text
        .chars()
        .filter(|&c| get_general_category(c) == GeneralCategory::Format)
        .count();
    if stray > 0 {
        hits.push(InvHit {
            name: "other invisible format chars".to_string(),
            count: stray,
            action: "delete".to_string(),
        });
        text = text
            .chars()
            .filter(|&c| get_general_category(c) != GeneralCategory::Format)
            .collect();
    }
    (text, hits)
}

fn pass_typographic(mut text: String, lex: &Lexicon) -> (String, Vec<TypoHit>) {
    let mut hits = Vec::new();
    let re_em = Regex::new(r"\s*—\s*").unwrap();
    let re_en_num = Regex::new(r"\s*–\s*(\d)").unwrap();
    let re_en_sp = Regex::new(r"\s+–\s+").unwrap();
    for entry in &lex.typographic {
        let count = text.matches(&entry.from).count();
        if count == 0 {
            continue;
        }
        hits.push(TypoHit {
            name: format!("{} {}", entry.from, entry.name),
            count,
            to: if entry.to.trim().is_empty() {
                "(space)".to_string()
            } else {
                entry.to.trim().to_string()
            },
        });
        if entry.from == "—" {
            text = re_em.replace_all(&text, ", ").to_string();
        } else if entry.from == "–" {
            text = re_en_num.replace_all(&text, "-$1").to_string();
            text = re_en_sp.replace_all(&text, ", ").to_string();
            text = text.replace('–', "-");
        } else {
            text = text.replace(&entry.from, &entry.to);
        }
    }
    text = Regex::new(r",\s*([,.;:!?])")
        .unwrap()
        .replace_all(&text, "$1")
        .to_string();
    text = Regex::new(r",\s*\n")
        .unwrap()
        .replace_all(&text, "\n")
        .to_string();
    (text, hits)
}

fn match_case(src: &str, repl: &str) -> String {
    if repl.is_empty() {
        return String::new();
    }
    let has_alpha = src.chars().any(|c| c.is_alphabetic());
    if has_alpha && src.chars().count() > 1 && src.chars().all(|c| !c.is_alphabetic() || c.is_uppercase()) {
        return repl.to_uppercase();
    }
    if src.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) {
        let mut chars = repl.chars();
        if let Some(first) = chars.next() {
            return first.to_uppercase().collect::<String>() + chars.as_str();
        }
    }
    repl.to_string()
}

fn pass_lexical(mut text: String, lex: &Lexicon) -> (String, Vec<LexHit>) {
    let mut hits = Vec::new();
    let mut entries: Vec<_> = lex.phrases.iter().chain(lex.words.iter()).collect();
    entries.sort_by(|a, b| b.find.len().cmp(&a.find.len()));
    for entry in entries {
        let pat = build_phrase_regex(&entry.find);
        let count = pat.find_iter(&text).count();
        if count == 0 {
            continue;
        }
        hits.push(LexHit {
            find: entry.find.clone(),
            replace: if entry.replace.is_empty() {
                "(deleted)".to_string()
            } else {
                entry.replace.clone()
            },
            count,
            family: entry.family.clone(),
        });
        let repl = entry.replace.clone();
        text = pat
            .replace_all(&text, |caps: &Captures| match_case(&caps[0], &repl))
            .to_string();
    }

    text = Regex::new(r"[ \t]{2,}")
        .unwrap()
        .replace_all(&text, " ")
        .to_string();
    text = Regex::new(r"(?m)^[ \t]*(?:[,.;:]+[ \t]*)+")
        .unwrap()
        .replace_all(&text, "")
        .to_string();
    text = Regex::new(r"(?m)^[ \t](\S)")
        .unwrap()
        .replace_all(&text, "$1")
        .to_string();
    text = Regex::new(r"\s+([,.;:!?])")
        .unwrap()
        .replace_all(&text, "$1")
        .to_string();
    text = Regex::new(r",\s*([,.;:!?])")
        .unwrap()
        .replace_all(&text, "$1")
        .to_string();
    text = text.replace("...", "\x00ELL\x00");
    text = Regex::new(r"\.\s*\.+")
        .unwrap()
        .replace_all(&text, ".")
        .to_string();
    text = Regex::new(r"([!?])\s*\.")
        .unwrap()
        .replace_all(&text, "$1")
        .to_string();
    text = text.replace("\x00ELL\x00", "...");
    text = Regex::new(r"(?m)^[ \t]+$")
        .unwrap()
        .replace_all(&text, "")
        .to_string();
    text = Regex::new(r"\n{3,}")
        .unwrap()
        .replace_all(&text, "\n\n")
        .to_string();
    let splice_re = Regex::new(r",\s*(also|so|still|basically|in the end)\s*,\s*").unwrap();
    text = splice_re
        .replace_all(&text, |caps: &Captures| {
            let w = &caps[1];
            let mut cs = w.chars();
            let cap = cs.next().unwrap().to_uppercase().collect::<String>() + cs.as_str();
            format!(". {cap}, ")
        })
        .to_string();
    (text, hits)
}

fn scan_structures(text: &str, lex: &Lexicon) -> Vec<StructHit> {
    let mut flags = Vec::new();
    for s in &lex.structures {
        if let Ok(re) = Regex::new(&format!("(?m){}", s.regex)) {
            let count = re.find_iter(text).count();
            if count > 0 {
                flags.push(StructHit {
                    name: s.name.clone(),
                    count,
                    fix: s.fix.clone(),
                });
            }
        }
    }
    let sent_re = Regex::new(r"[^.!?\n]+[.!?]*").unwrap();
    let lens: Vec<f64> = sent_re
        .find_iter(text)
        .map(|m| m.as_str().split_whitespace().count())
        .filter(|&n| n > 2)
        .map(|n| n as f64)
        .collect();
    if lens.len() >= 4 {
        let m = mean(&lens);
        let cv = if m > 0.0 { pstdev(&lens) / m } else { 0.0 };
        if cv < 0.35 {
            flags.push(StructHit {
                name: format!("Uniform sentence length (variation {cv:.2})"),
                count: lens.len(),
                fix: "Break one sentence in half. Let another run long. Machines write even."
                    .to_string(),
            });
        }
    }
    flags
}

fn restore_capitals(original: &str, text: &str) -> String {
    let start_re = Regex::new(r"(?:^|[.!?]\s+|\n)\s*([A-Za-z])").unwrap();
    let starts: Vec<char> = start_re
        .captures_iter(original)
        .filter_map(|c| c[1].chars().next())
        .collect();
    if starts.is_empty() || starts.iter().filter(|c| c.is_uppercase()).count() * 2 < starts.len() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut cap_next = true;
    for ch in text.chars() {
        if cap_next && ch.is_ascii_lowercase() {
            out.push(ch.to_ascii_uppercase());
            cap_next = false;
        } else {
            out.push(ch);
            if matches!(ch, '.' | '!' | '?' | '\n') {
                cap_next = true;
            } else if !ch.is_whitespace() {
                cap_next = false;
            }
        }
    }
    out
}

pub fn humanize(raw: &str, lex: &Lexicon) -> (String, HumanizeReport) {
    let (stashed, urls) = protect_urls(raw);
    let (t1, invisible) = pass_invisible(stashed, lex);
    let (t2, typographic) = pass_typographic(t1, lex);
    let (t3, lexical) = pass_lexical(t2, lex);
    let t4 = restore_capitals(raw, &t3);
    let structures = scan_structures(&t4, lex);
    let final_text = restore_urls(t4, &urls).trim().to_string() + "\n";
    (
        final_text,
        HumanizeReport {
            invisible,
            typographic,
            lexical,
            structures,
        },
    )
}

pub fn render_report(r: &HumanizeReport) {
    let head = |title: &str| {
        eprintln!("\n{title}\n{}", "-".repeat(title.len()));
    };
    let total: usize = r.invisible.iter().map(|h| h.count).sum::<usize>()
        + r.typographic.iter().map(|h| h.count).sum::<usize>()
        + r.lexical.iter().map(|h| h.count).sum::<usize>();
    head("HUMANIZE REPORT");
    eprintln!(
        "{total} machine artefacts removed, {} structural tells flagged for rewrite",
        r.structures.len()
    );
    if !r.invisible.is_empty() {
        head("1. INVISIBLE CHARACTERS");
        for h in &r.invisible {
            eprintln!("  {:>3}x  {}  -> {}", h.count, h.name, h.action);
        }
    }
    if !r.typographic.is_empty() {
        head("2. TYPOGRAPHY");
        for h in &r.typographic {
            eprintln!("  {:>3}x  {}  -> {}", h.count, h.name, h.to);
        }
    }
    if !r.lexical.is_empty() {
        head("3. SLOP LEXICON");
        for h in &r.lexical {
            eprintln!("  {:>3}x  {}  -> {}   [{}]", h.count, h.find, h.replace, h.family);
        }
    }
    if !r.structures.is_empty() {
        head("4. STRUCTURAL TELLS  (not auto-fixed - rewrite these yourself)");
        for h in &r.structures {
            eprintln!("  {:>3}x  {}\n        {}", h.count, h.name, h.fix);
        }
    }
    if r.invisible.is_empty()
        && r.typographic.is_empty()
        && r.lexical.is_empty()
        && r.structures.is_empty()
    {
        head("CLEAN");
        eprintln!("  Nothing to strip.");
    }
    eprintln!();
}
