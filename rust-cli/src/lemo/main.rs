use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const EMBEDDED_INDEX: &str = include_str!("styles_index.json");

#[derive(Debug, Clone, Deserialize, Serialize)]
struct StyleEntry {
    slug: String,
    num: String,
    en: String,
    cn: String,
    category: String,
    category_cn: String,
    film: String,
    line: String,
    uses: Vec<String>,
    dur: f64,
}

#[derive(Debug, Deserialize)]
struct SrtCue {
    t0: f64,
    t1: f64,
    text: String,
}

#[derive(Debug, Serialize)]
struct ToolStatus {
    name: &'static str,
    ok: bool,
    version: String,
    note: String,
}

#[derive(Parser)]
#[command(
    name = "ag-lemo",
    version,
    about = "Fast single-binary Rust CLI for Lemo-Opuscar: instant 100-style search, info, system checks, project scaffolding, and SRT export."
)]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List all bundled Lemo-Opuscar film styles grouped by category
    List {
        /// Filter by category name substring (case-insensitive)
        #[arg(long)]
        category: Option<String>,
        /// Output JSON
        #[arg(long)]
        json: bool,
    },
    /// Search styles across slug, English/Chinese title, category, use cases, and tagline
    Search {
        /// Search query
        query: String,
        /// Output JSON
        #[arg(long)]
        json: bool,
    },
    /// Show detailed metadata and STYLE.md path for a style slug
    Info {
        /// Style folder slug (e.g. watercolor, ukiyoe, satellite-briefing)
        slug: String,
        /// Optional library path override
        #[arg(long)]
        lib: Option<PathBuf>,
        /// Output JSON
        #[arg(long)]
        json: bool,
    },
    /// Check system prerequisites (node >= 20, ffmpeg >= 7, python3 >= 3.11, uv, cargo)
    Check {
        /// Optional library path override
        #[arg(long)]
        lib: Option<PathBuf>,
        /// Output JSON
        #[arg(long)]
        json: bool,
    },
    /// Scaffold a new film project folder wired to the Lemo-Opuscar library
    New {
        /// Style folder slug (e.g. watercolor)
        slug: String,
        /// Project folder to create
        dir: PathBuf,
        /// Optional library path override
        #[arg(long)]
        lib: Option<PathBuf>,
    },
    /// Export cues.json to SRT (exact parity with core/render/srt.py) with optional checks
    Srt {
        /// Input JSON file: [{"t0": 1.2, "t1": 3.4, "text": "..."}, ...]
        input: PathBuf,
        /// Output SRT file
        output: PathBuf,
        /// Print cue validation warnings (overlaps trimmed, high CPS, empty text)
        #[arg(long)]
        check: bool,
    },
}

fn load_index() -> Vec<StyleEntry> {
    serde_json::from_str(EMBEDDED_INDEX).expect("embedded styles_index.json must be valid JSON")
}

fn detect_lib(override_path: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = override_path {
        if p.join("AGENTS.md").is_file() {
            return Some(p.to_path_buf());
        }
    }
    if let Ok(env_lib) = std::env::var("LEMO_OPUSCAR_HOME") {
        let p = PathBuf::from(env_lib);
        if p.join("AGENTS.md").is_file() {
            return Some(p);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let home_p = PathBuf::from(&home);
        for candidate in [
            home_p.join("antigravity-skills/lemo-opuscar"),
            home_p.join("lemo-opuscar"),
        ] {
            if candidate.join("AGENTS.md").is_file() {
                return Some(candidate);
            }
        }
    }
    let rel = PathBuf::from("lemo-opuscar");
    if rel.join("AGENTS.md").is_file() {
        return Some(rel);
    }
    None
}

fn run_ver(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).output().ok()?;
    if !out.status.success() && out.stdout.is_empty() && out.stderr.is_empty() {
        return None;
    }
    let text = if !out.stdout.is_empty() {
        String::from_utf8_lossy(&out.stdout)
    } else {
        String::from_utf8_lossy(&out.stderr)
    };
    text.lines().next().map(|s| s.trim().to_string())
}

fn parse_major_after(line: &str, prefix: &str) -> Option<u32> {
    let s = line.trim().strip_prefix(prefix).unwrap_or(line.trim());
    let s = s.strip_prefix('v').unwrap_or(s);
    let s = s.strip_prefix('n').unwrap_or(s);
    s.split(|c: char| !c.is_ascii_digit())
        .find(|p| !p.is_empty())?
        .parse()
        .ok()
}

fn fmt_srt_ts(sec: f64) -> String {
    let clamped = if sec > 0.0 { sec } else { 0.0 };
    // Round whole value to milliseconds first so carries aren't lost (1.9996 -> 00:00:02,000)
    let ms = (clamped * 1000.0).round() as u64;
    let h = ms / 3_600_000;
    let m = (ms / 60_000) % 60;
    let s = (ms / 1_000) % 60;
    let rem = ms % 1_000;
    format!("{h:02}:{m:02}:{s:02},{rem:03}")
}

fn convert_cues_to_srt(mut cues: Vec<SrtCue>, check: bool) -> (String, usize, Vec<String>) {
    cues.sort_by(|a, b| a.t0.total_cmp(&b.t0));
    let mut warnings = Vec::new();
    let len = cues.len();
    for k in 0..len.saturating_sub(1) {
        let next_t0 = cues[k + 1].t0;
        if cues[k].t1 > next_t0 {
            if check {
                warnings.push(format!(
                    "cue {} overlapped cue {} ({:.3}s > {:.3}s); trimmed",
                    k + 1,
                    k + 2,
                    cues[k].t1,
                    next_t0
                ));
            }
            cues[k].t1 = next_t0;
        }
    }
    let mut parts = Vec::with_capacity(len);
    for (k, c) in cues.iter().enumerate() {
        if check {
            let dur = c.t1 - c.t0;
            if c.text.trim().is_empty() {
                warnings.push(format!("cue {} has empty text", k + 1));
            }
            if dur <= 0.0 {
                warnings.push(format!("cue {} has non-positive duration ({dur:.3}s)", k + 1));
            } else {
                let chars = c.text.chars().count() as f64;
                let cps = chars / dur;
                if cps > 25.0 {
                    warnings.push(format!("cue {} reading speed is high ({cps:.1} chars/s)", k + 1));
                }
            }
        }
        parts.push(format!(
            "{}\n{} --> {}\n{}\n",
            k + 1,
            fmt_srt_ts(c.t0),
            fmt_srt_ts(c.t1),
            c.text
        ));
    }
    (parts.join("\n"), len, warnings)
}

fn filter_styles<'a>(styles: &'a [StyleEntry], query: &str) -> Vec<&'a StyleEntry> {
    let q = query.trim().to_lowercase();
    styles
        .iter()
        .filter(|s| {
            s.slug.to_lowercase().contains(&q)
                || s.en.to_lowercase().contains(&q)
                || s.cn.to_lowercase().contains(&q)
                || s.category.to_lowercase().contains(&q)
                || s.category_cn.to_lowercase().contains(&q)
                || s.film.to_lowercase().contains(&q)
                || s.line.to_lowercase().contains(&q)
                || s.uses.iter().any(|u| u.to_lowercase().contains(&q))
        })
        .collect()
}

fn scaffold_project(style: &StyleEntry, dir: &Path, lib: Option<&Path>) -> Result<(), String> {
    if dir.exists() && fs::read_dir(dir).map(|mut r| r.next().is_some()).unwrap_or(false) {
        return Err(format!("target directory is not empty: {}", dir.display()));
    }
    let dir_str = dir.to_string_lossy();
    if dir_str.contains('#') || dir_str.contains('?') {
        return Err("project path must not contain '#' or '?'".to_string());
    }
    fs::create_dir_all(dir).map_err(|e| format!("failed to create dir: {e}"))?;
    let lib_str = lib
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "$HOME/antigravity-skills/lemo-opuscar".to_string());

    let treatment = format!(
        "# Treatment — {en} ({slug})\n\n\
         - **Style:** {en} ({cn})\n\
         - **Category:** {cat}\n\
         - **Reference Demo:** *{film}*\n\
         - **Style Spec:** `{lib}/styles/{slug}/STYLE.md`\n\n\
         ## 1. Concept & Logline\n_Write a one-sentence story here._\n\n\
         ## 2. Duration, Aspect & Audio\n- Target length: 30s · 1920x1080 @ 24fps (adjust to style)\n- Voice / Music / SFX notes:\n\n\
         ## 3. Beat Sheet\n| # | Time | Visual | Audio / Text |\n| --- | --- | --- | --- |\n| 1 | 0–5s | Opening shot | Hook |\n",
        en = style.en,
        slug = style.slug,
        cn = style.cn,
        cat = style.category,
        film = style.film,
        lib = lib_str
    );

    let index_html = format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\" />\n  <title>{en}</title>\n  <style>\n    html, body {{ margin: 0; background: #0b0f19; color: #f8fafc; overflow: hidden; }}\n    canvas {{ display: block; width: 100vw; height: 100vh; }}\n  </style>\n</head>\n<body>\n  <canvas id=\"c\" width=\"1920\" height=\"1080\"></canvas>\n  <script type=\"module\">\n    // Library helpers are served at /core/lib.js and /node_modules/three/...\n    const ctx = document.getElementById('c').getContext('2d');\n    window.renderFrame = (t) => {{\n      ctx.fillStyle = '#0b0f19';\n      ctx.fillRect(0, 0, 1920, 1080);\n      ctx.fillStyle = '#f8fafc';\n      ctx.font = 'bold 72px sans-serif';\n      ctx.fillText('{en}', 120, 520);\n      ctx.font = '32px monospace';\n      ctx.fillStyle = '#38bdf8';\n      ctx.fillText('t = ' + t.toFixed(2) + 's  ·  style: {slug}', 120, 590);\n    }};\n    window.renderFrame(0);\n  </script>\n</body>\n</html>\n",
        en = style.en,
        slug = style.slug
    );

    let build_sh = format!(
        "#!/usr/bin/env bash\nset -euo pipefail\nLIB=\"{lib}\"\nPROJECT=\"$(cd \"$(dirname \"$0\")\" && pwd)\"\n\necho \"Rendering preview stills from $PROJECT using $LIB\"\n(cd \"$LIB\" && node core/render/still.mjs \"$PROJECT\" 0.0 1.5 3.0)\n",
        lib = lib_str
    );

    fs::write(dir.join("TREATMENT.md"), treatment).map_err(|e| e.to_string())?;
    fs::write(dir.join("index.html"), index_html).map_err(|e| e.to_string())?;
    let build_path = dir.join("build.sh");
    fs::write(&build_path, build_sh).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&build_path).map_err(|e| e.to_string())?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&build_path, perms).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let styles = load_index();

    match cli.cmd {
        Commands::List { category, json } => {
            let filtered: Vec<&StyleEntry> = styles
                .iter()
                .filter(|s| match &category {
                    Some(cat) => s.category.to_lowercase().contains(&cat.to_lowercase()),
                    None => true,
                })
                .collect();
            if json {
                println!("{}", serde_json::to_string_pretty(&filtered).unwrap());
                return ExitCode::SUCCESS;
            }
            let mut groups: BTreeMap<&str, Vec<&StyleEntry>> = BTreeMap::new();
            for s in &filtered {
                groups.entry(s.category.as_str()).or_default().push(s);
            }
            println!("\nLEMO-OPUSCAR STYLES  ·  {} style(s)\n{}", filtered.len(), "=".repeat(62));
            for (cat, items) in groups {
                println!("\n  [{cat}] ({})", items.len());
                for s in items {
                    println!("    {:<24} {:<36} {}", s.slug, s.en, s.cn);
                }
            }
            println!();
            ExitCode::SUCCESS
        }
        Commands::Search { query, json } => {
            let hits = filter_styles(&styles, &query);
            if json {
                println!("{}", serde_json::to_string_pretty(&hits).unwrap());
                return ExitCode::SUCCESS;
            }
            if hits.is_empty() {
                eprintln!("No styles matched \"{query}\". Try `ag-lemo list`.");
                return ExitCode::from(1);
            }
            println!("\nSEARCH \"{query}\"  ·  {} match(es)\n{}", hits.len(), "=".repeat(62));
            for s in hits {
                println!("  {:<24} {} ({})", s.slug, s.en, s.cn);
                if !s.line.is_empty() {
                    println!("                           {}", s.line);
                }
            }
            println!();
            ExitCode::SUCCESS
        }
        Commands::Info { slug, lib, json } => {
            let Some(s) = styles.iter().find(|s| s.slug == slug) else {
                eprintln!("Unknown style slug: {slug}");
                return ExitCode::from(2);
            };
            let lib_path = detect_lib(lib.as_deref());
            if json {
                println!("{}", serde_json::to_string_pretty(s).unwrap());
                return ExitCode::SUCCESS;
            }
            println!("\n{} ({})\n{}", s.en, s.cn, "=".repeat(62));
            println!("  Slug:      {}", s.slug);
            println!("  Category:  {} / {}", s.category, s.category_cn);
            println!("  Demo Film: {} ({:.1}s)", s.film, s.dur);
            if !s.uses.is_empty() {
                println!("  Best For:  {}", s.uses.join(", "));
            }
            if !s.line.is_empty() {
                println!("  Summary:   {}", s.line);
            }
            if let Some(lp) = lib_path {
                println!("  STYLE.md:  {}", lp.join("styles").join(&s.slug).join("STYLE.md").display());
            }
            println!();
            ExitCode::SUCCESS
        }
        Commands::Check { lib, json } => {
            let mut tools = Vec::new();
            let node_v = run_ver("node", &["-v"]).unwrap_or_default();
            let node_maj = parse_major_after(&node_v, "");
            tools.push(ToolStatus {
                name: "node",
                ok: node_maj.map(|m| m >= 20).unwrap_or(false),
                version: if node_v.is_empty() { "missing".into() } else { node_v },
                note: "needs >= 20".into(),
            });

            let ff_v = run_ver("ffmpeg", &["-version"]).unwrap_or_default();
            let ff_maj = parse_major_after(&ff_v, "ffmpeg version ");
            tools.push(ToolStatus {
                name: "ffmpeg",
                ok: ff_maj.map(|m| m >= 7).unwrap_or(false),
                version: ff_maj.map(|m| format!("{m}.x")).unwrap_or_else(|| "missing".into()),
                note: "recommended >= 7 (Ubuntu 24.04 ships 6.1)".into(),
            });

            let py_v = run_ver("python3", &["--version"]).unwrap_or_default();
            let py_ok = py_v
                .split_whitespace()
                .nth(1)
                .and_then(|v| {
                    let mut it = v.split('.');
                    let maj: u32 = it.next()?.parse().ok()?;
                    let min: u32 = it.next()?.parse().ok()?;
                    Some(maj > 3 || (maj == 3 && min >= 11))
                })
                .unwrap_or(false);
            tools.push(ToolStatus {
                name: "python3",
                ok: py_ok,
                version: if py_v.is_empty() { "missing".into() } else { py_v },
                note: "needs >= 3.11".into(),
            });

            let uv_v = run_ver("uv", &["--version"]).unwrap_or_default();
            tools.push(ToolStatus {
                name: "uv",
                ok: !uv_v.is_empty(),
                version: if uv_v.is_empty() { "optional".into() } else { uv_v },
                note: "optional fast venv installer".into(),
            });

            let lib_path = detect_lib(lib.as_deref());
            if json {
                let payload = serde_json::json!({
                    "lib": lib_path.as_ref().map(|p| p.display().to_string()),
                    "styles": styles.len(),
                    "tools": tools,
                });
                println!("{}", serde_json::to_string_pretty(&payload).unwrap());
            } else {
                println!("\nLEMO-OPUSCAR ENVIRONMENT CHECK\n{}", "=".repeat(62));
                for t in &tools {
                    let mark = if t.ok { "PASS" } else { "WARN" };
                    println!("  {mark}  {:<10} {:<24} ({})", t.name, t.version, t.note);
                }
                match &lib_path {
                    Some(lp) => println!("  LIB   {}", lp.display()),
                    None => println!("  LIB   not found (pass --lib or set LEMO_OPUSCAR_HOME)"),
                }
                println!("  INDEX {} styles embedded in ag-lemo\n", styles.len());
            }
            ExitCode::SUCCESS
        }
        Commands::New { slug, dir, lib } => {
            let Some(s) = styles.iter().find(|s| s.slug == slug) else {
                eprintln!("Unknown style slug: {slug}");
                return ExitCode::from(2);
            };
            let lib_path = detect_lib(lib.as_deref());
            if let Err(err) = scaffold_project(s, &dir, lib_path.as_deref()) {
                eprintln!("Error: {err}");
                return ExitCode::from(2);
            }
            println!("Scaffolded {} project in {}", s.slug, dir.display());
            println!("  Next: edit TREATMENT.md, then run {}/build.sh", dir.display());
            ExitCode::SUCCESS
        }
        Commands::Srt { input, output, check } => {
            let raw = match fs::read_to_string(&input) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Error reading {}: {e}", input.display());
                    return ExitCode::from(2);
                }
            };
            let cues: Vec<SrtCue> = match serde_json::from_str(&raw) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("Invalid cues JSON in {}: {e}", input.display());
                    return ExitCode::from(2);
                }
            };
            let (srt, count, warnings) = convert_cues_to_srt(cues, check);
            if let Err(e) = fs::write(&output, srt) {
                eprintln!("Error writing {}: {e}", output.display());
                return ExitCode::from(2);
            }
            println!("{} {count} cues", output.display());
            for w in warnings {
                eprintln!("  warn: {w}");
            }
            ExitCode::SUCCESS
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_index_loads_and_searches() {
        let styles = load_index();
        assert!(styles.len() >= 99, "expected >=99 styles, got {}", styles.len());
        let hits = filter_styles(&styles, "watercolor");
        assert!(hits.iter().any(|s| s.slug == "watercolor"));
    }

    #[test]
    fn srt_rounds_ms_before_split_and_trims_overlap() {
        let cues = vec![
            SrtCue { t0: 1.9996, t1: 4.5, text: "Second".into() },
            SrtCue { t0: 0.0, t1: 3.0, text: "First".into() },
        ];
        let (srt, count, warns) = convert_cues_to_srt(cues, true);
        assert_eq!(count, 2);
        assert!(srt.contains("00:00:00,000 --> 00:00:02,000"));
        assert!(srt.contains("00:00:02,000 --> 00:00:04,500"));
        assert!(!warns.is_empty(), "expected overlap warning");
    }

    #[test]
    fn parse_major_handles_ffmpeg_and_node() {
        assert_eq!(parse_major_after("ffmpeg version 6.1.1-3ubuntu5", "ffmpeg version "), Some(6));
        assert_eq!(parse_major_after("ffmpeg version n7.1", "ffmpeg version "), Some(7));
        assert_eq!(parse_major_after("v22.23.5", ""), Some(22));
    }

    #[test]
    fn scaffold_creates_project_files() {
        let styles = load_index();
        let s = styles.iter().find(|x| x.slug == "watercolor").unwrap();
        let tmp = std::env::temp_dir().join(format!("ag_lemo_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        scaffold_project(s, &tmp, Some(Path::new("/tmp/lib"))).unwrap();
        assert!(tmp.join("TREATMENT.md").is_file());
        assert!(tmp.join("index.html").is_file());
        assert!(tmp.join("build.sh").is_file());
        let _ = fs::remove_dir_all(&tmp);
    }
}
