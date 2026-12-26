<div align="center">

<a href="https://github.com/8toy/antigravity-skills">
  <img src="docs/images/hero-banner.png" width="100%" alt="antigravity-skills — 42 AI Agent Skills across 5 suites + 3 standalone Rust CLIs (ag-ig, ag-yt & ag-lemo)" />
</a>

<br />

<img src="docs/images/animated-tagline.svg" width="88%" alt="42 AI Agent Skills · 5 Suites · 3 Rust CLIs · 100 Film Styles · Up to 13.7x Faster" />

<br /><br />

<p>
  <strong>Stop rewriting creator prompts: 42 skills, 5 suites, 3 Rust CLIs.</strong><br />
  100 pure-code film styles, layered documentaries, 16 animated short templates, Instagram &amp; YouTube growth — one symlink install.
</p>

<p>
  <a href="https://8toy.github.io/antigravity-skills/"><img src="https://img.shields.io/badge/Live_Docs-GitHub_Pages-B83B1D?style=for-the-badge" alt="Live GitHub Pages" /></a>
  <a href="https://github.com/8toy/antigravity-skills/actions/workflows/ci.yml"><img src="https://github.com/8toy/antigravity-skills/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="#stats--benchmarks"><img src="https://img.shields.io/badge/Skills-42_(5_Suites)-38BDF8?style=for-the-badge" alt="42 Skills" /></a>
  <a href="#stats--benchmarks"><img src="https://img.shields.io/badge/Rust_CLIs-ag--ig_%2B_ag--yt_%2B_ag--lemo-EF4444?style=for-the-badge&logo=rust&logoColor=white" alt="3 Rust CLIs" /></a>
  <a href="#upstream-credits--licenses"><img src="https://img.shields.io/badge/License-MIT_%2F_CC_BY--NC_4.0-10B981?style=for-the-badge" alt="Mixed Licenses" /></a>
  <a href="https://t.me/PythonBotz"><img src="https://img.shields.io/badge/Telegram-PythonBotz-26A5E4?style=for-the-badge&logo=telegram&logoColor=white" alt="Telegram Channel" /></a>
  <a href="https://t.me/TagCost"><img src="https://img.shields.io/badge/Owner-%40TagCost-0EA5E9?style=for-the-badge&logo=telegram&logoColor=white" alt="Owner @TagCost" /></a>
</p>

<p>
  <sub>Works with any <code>SKILL.md</code>-compatible agent:&nbsp; <strong>Claude Code</strong> · <strong>Antigravity</strong> · <strong>Codex</strong> · <strong>Cursor</strong> · <strong>Windsurf</strong></sub>
</p>

<p>
  <a href="https://8toy.github.io/antigravity-skills/"><strong>🌐 Docs Site</strong></a> &nbsp;·&nbsp;
  <a href="#-youtube-skills"><strong>YouTube</strong></a> &nbsp;·&nbsp;
  <a href="#-lemo-opuscar"><strong>Lemo-Opuscar</strong></a> &nbsp;·&nbsp;
  <a href="#-docucast"><strong>docucast</strong></a> &nbsp;·&nbsp;
  <a href="#-animation-skills"><strong>Animations</strong></a> &nbsp;·&nbsp;
  <a href="#-instagram-skills"><strong>Instagram</strong></a> &nbsp;·&nbsp;
  <a href="#stats--benchmarks"><strong>Stats</strong></a> &nbsp;·&nbsp;
  <a href="#how-to-install"><strong>How to Install</strong></a> &nbsp;·&nbsp;
  <a href="#upstream-credits--licenses"><strong>Licenses</strong></a>
</p>

<br />

<img src="docs/images/animated-pipeline.svg" width="100%" alt="Animated 6-stage creator pipeline: Script & Hooks → Real Geo & Evidence → Analog Paper-Cuts → Human Voice → Remotion + QA → 16:9 & 9:16 Pack" />

</div>

<img src="docs/images/animated-divider.svg" width="100%" alt="" />

## 📺 youtube-skills

<a href="youtube-skills/"><img src="docs/images/card-youtube.png" width="100%" alt="youtube-skills — 11 YouTube workflows paired with ag-yt 2.7 MB Rust CLI" /></a>

**11 end-to-end YouTube workflows paired with `ag-yt` (`2.7 MB` Rust CLI) — zero runtime dependencies, up to `9.6×` faster than Python 3, `100%` exact JSON parity.** Score hooks against **21 formulas**, lint title + thumbnail pairings for mobile/desktop cuts, trim dead air, analyze retention CSVs, extract Shorts, and validate chapters completely offline.

<table>
<tr>
<th align="center" width="56%">YouTube Documentary Demo (<code>16:9</code> · <code>4:18</code> · 52 Cuts)</th>
<th align="center" width="44%">Mobile-Safe Thumbnail (<code>100/100</code> Lint)</th>
</tr>
<tr>
<td align="center">
  <img src="docs/images/panama-yt-demo.gif" width="100%" alt="Animated preview of The Panama Papers Split Verdict of 2026 YouTube documentary: skyline hook, analog John Doe paper-cut, real 191-country Natural Earth map, verdict split dashboard, and 2026 $83M bank fines clipping" />
  <br /><sub><strong>Real Geography (Natural Earth 50m)</strong> · <strong>9-Emotion Voice</strong> · <code>-14.5 LUFS</code></sub>
</td>
<td align="center">
  <img src="docs/images/panama-yt-thumb.jpg" width="100%" alt="Panama Papers YouTube split thumbnail: 28 FREE. vs $83M. IN 91 DAYS" />
  <br /><sub>Paired with <em>"The Panama Papers Split Verdict of 2026"</em> (39 chars · zero word overlap)</sub>
</td>
</tr>
</table>

<details>
<summary><strong>Preview Analog Paper-Cuts Showcase &amp; Vertical Companion Reel (<code>9:16</code>)</strong></summary>

<br />

![4 real analog scanned-style paper-cuts: John Doe $0 paid, global fallout, 2026 $83M bank fines, and 28 acquitted](docs/images/panama-papercuts.jpg)

<p align="center">
  <img src="docs/images/panama-reel-demo.gif" width="250" alt="Vertical 9:16 Panama Papers companion Reel combining /vox paper-cuts, shell-layer animation, Natural Earth map, and verdict bars" />
  <br /><sub>Companion <code>9:16</code> Reel (<code>50.8s</code> · <strong>22 cuts</strong> · <code>-14.1 LUFS</code> · <code>0</code> caption overlaps) built from the same script using <code>/yt-script</code> + <code>/ig-reel</code> + <code>/vox</code></sub>
</p>

</details>

```text
$ ag-yt title --title "The Panama Papers Split Verdict of 2026" --thumb "28 FREE. $83M."

  "The Panama Papers Split Verdict of 2026"
  39 chars   score 100/100
    ok              39 characters, inside the 60-character desktop cut
    ok              carries a concrete figure (2026)
    ok              thumbnail and title carry different words

$ ag-yt hookscore --hook "Before you say the Panama Papers failed, why did 2026 cost two banks $83 million? Wait, in just 91 days, New York regulators hit them hard."

  Before you say the Panama Papers failed, why did 2026 cost two banks $83 million? Wait, in just 91 days, New York regulators hit them hard.
  ------------------------------------------------------------------------
    SPECIFICITY  100  ####################
    ADDRESS       76  ###############
    STAKES        88  #################
    CURIOSITY     58  ###########
    BREVITY       86  #################
    VERDICT       72  STRONG
    formula      The Warning  (1 pattern matched)
    weakest      CURIOSITY - cut the half of the sentence that answers itself
```

<details>
<summary><strong>All 11 YouTube skills &amp; <code>ag-yt</code> subcommands</strong></summary>

<br />

| Skill | Purpose | Companion Tool |
| --- | --- | --- |
| `yt-script` | Full spoken script with `[ON SCREEN]` beats &amp; 21 hook formulas | `ag-yt hookscore`, `hooks.json` |
| `yt-package` | Title + thumbnail pairing linter (desktop 60c / mobile 40c / overlap) | `ag-yt title` |
| `yt-edit` | Transcript dead-air &amp; retake cut-list (EDL) | `deadair.py` |
| `yt-comment` | Comment triage &amp; high-signal replies | — |
| `yt-plan` | Weekly YouTube publishing &amp; packaging calendar | — |
| `yt-viral` | Outlier ranking &amp; niche swipe file | `swipe.py` |
| `yt-retention` | Audience retention CSV drop-off analyzer | `retention.py` |
| `yt-shorts` | Extract high-hook Shorts from long-form scripts | — |
| `yt-seo` | Copy-ready description, tags &amp; target search queries | — |
| `yt-chapters` | Validated YouTube timestamp chapters (`00:00` rules) | `chapters.py` |
| `yt-audit` | Full channel audit ending in one highest-leverage fix | — |

| Command | Action |
| --- | --- |
| `ag-yt hookscore [file] [--hook "..."] [--json]` | Scores hooks across 5 properties + 21 embedded formulas (**3.2× faster**) |
| `ag-yt title [file] [--title "..."] [--thumb "..."] [--json]` | Lints title length, mobile cut, caps, vague words &amp; thumb overlap (**9.6× faster**) |

</details>

<img src="docs/images/animated-divider.svg" width="100%" alt="" />

## 🎬 Lemo-Opuscar

<a href="lemo-opuscar/styles/README.md"><img src="docs/images/card-lemo.png" width="100%" alt="Lemo-Opuscar — 100 pure-code film styles with ag-lemo Rust CLI" /></a>

**100 film styles, zero video generation API: your agent directs, draws, scores, and renders short films in code.** Includes the lean style library (`STYLE.md` + `core/` + `tools/` + `plugin/`), paired with **`ag-lemo`**, a **`1.1 MB`** standalone Rust CLI for instant style search, system checks, project scaffolding, and **13.7× faster** SRT export.

<p>
  <a href="lemo-opuscar/styles/README.md"><img src="https://img.shields.io/badge/▶_Browse_100_Styles-Style_Index-8E1B1B?style=for-the-badge" alt="Browse 100 Styles" /></a>
  <a href="rust-cli/src/lemo/main.rs"><img src="https://img.shields.io/badge/ag--lemo-1.1_MB_Rust_CLI-D4B064?style=for-the-badge&logo=rust&logoColor=white" alt="ag-lemo Rust CLI" /></a>
</p>

```text
$ ag-lemo check
  PASS  node       v22.23.5                 (needs >= 20)
  WARN  ffmpeg     6.x                      (recommended >= 7 (Ubuntu 24.04 ships 6.1))
  PASS  python3    Python 3.12.16           (needs >= 3.11)
  PASS  uv         uv 0.13.9                (optional fast venv installer)
  INDEX 100 styles embedded in ag-lemo

$ ag-lemo search "paper"
  comic-history            Comic History Cartoon (搞笑历史卡通)
  marker-paper             Marker on Paper (马克笔白纸速写)
  paper-lantern            Paper-cut Lightbox (纸雕灯影)
  paper-popup              Paper Pop-up Book (纸片立体书)
  papercut-red             Red Paper-cut (红色窗花剪纸)  ... (7 matches)
```

<details>
<summary><strong><code>ag-lemo</code> commands &amp; bundle notes</strong></summary>

<br />

| Command | Action |
| --- | --- |
| `ag-lemo list [--category <cat>] [--json]` | Lists all 100 embedded film styles grouped by category |
| `ag-lemo search <query> [--json]` | Instant search across English/Chinese names, slugs, uses &amp; taglines |
| `ag-lemo info <slug> [--lib <path>]` | Shows style details, demo film length &amp; `STYLE.md` path |
| `ag-lemo check [--lib <path>] [--json]` | Verifies `node >= 20`, `ffmpeg >= 7`, `python3 >= 3.11`, and `uv` |
| `ag-lemo new <slug> <dir> [--lib <path>]` | Scaffolds `TREATMENT.md`, `index.html`, and executable `build.sh` |
| `ag-lemo srt cues.json out.srt [--check]` | Exact Rust port of `core/render/srt.py` (**13.7× faster**, CPS/overlap checks) |

- **Lean bundle (`17 MB`):** Includes guides, `core/`, `tools/`, `plugin/`, and all 100 `STYLE.md`/`style.json` specs. Heavy demo videos, posters, and third-party showcase media (`styles/*/demo/`, `styleboard/`, `docs/`) are excluded to keep this repo light and free of third-party character assets.
- **Note on `✦` styles:** 3 styles (*Manga Panels*, *Text Flash Cuts*, *Comic History Cartoon*) require an external image generator; all other styles run purely from code.
- **Docs license:** Lemo-Opuscar Markdown docs are **CC BY-NC 4.0** (code is MIT) — see [Upstream Credits &amp; Licenses](#upstream-credits--licenses).

</details>

<img src="docs/images/animated-divider.svg" width="100%" alt="" />

## 🎥 docucast

<a href="docucast/SKILL.md"><img src="docs/images/card-docucast.png" width="100%" alt="docucast — Layered story documentaries with Remotion & procedural audio" /></a>

**Every shot is built from separate depth layers under a moving camera — never a flat slideshow.** Painted background plate, transparent cut-outs, floating Polaroids, dust motes, kinetic captions, and code-synthesized SFX/music (`sfx.py`, `music.py`), rendered with Remotion.

<p align="center">
  <img src="docs/images/newton-demo.gif" width="88%" alt="Animated V2 preview of 7:54 Isaac Newton documentary: AI apple orchard, /vox England paper map, torn paper-cut evidence, AI prism rainbow beam, Lemo-Opuscar cannonball orbit, and Royal Mint crisis" />
  <br /><sub>Real <strong><code>7:54</code></strong> <strong>Isaac Newton V2</strong> documentary (<strong>54 cuts</strong>) · <strong>12 AI plates</strong> · <strong>17 Wikimedia sources</strong> · <strong>6 Vox paper-cuts</strong> · <strong>8 code animations</strong> · <code>-14.9 LUFS</code></sub>
</p>

<details>
<summary><strong>View 12-frame V2 Isaac Newton storyboard &amp; AI prism frame</strong></summary>

<br />

![12-frame V2 Isaac Newton documentary storyboard](docs/images/newton-showcase-grid.jpg)
![AI-illustrated Newton prism light-beam chamber](docs/images/showcase-newton.jpg)

</details>

```bash
zsh docucast/scripts/setup.sh check        # Verify prerequisites
zsh docucast/scripts/setup.sh install      # Install Remotion kit & Python venv
zsh docucast/scripts/setup.sh new 001-topic
```

<img src="docs/images/animated-divider.svg" width="100%" alt="" />

## ✨ animation-skills

<a href="animation-skills/"><img src="docs/images/card-animations.png" width="100%" alt="animation-skills — 16 pure-code animated short styles" /></a>

**16 ready-to-render vertical &amp; widescreen animation styles built in Three.js, GSAP, Canvas &amp; Playwright Chromium.** Zero AI video credits required — ideal for Reels, Shorts, explainers, and product breakdowns.

<table>
<tr>
<th align="center" width="38%">Animated Reel (<code>9:16</code> · <code>44.8s</code>)</th>
<th align="center" width="30%">3D Paper Map (<code>/vox</code>)</th>
<th align="center" width="32%">Clean Cover (<code>9:16</code>)</th>
</tr>
<tr>
<td align="center"><img src="docs/images/showcase-demo.gif" width="235" alt="Animated demo cycling through hook, 3D Vox Europe paper map, torn paper-cut clipping, and hard off-switch scene" /></td>
<td align="center"><img src="docs/images/style-vox-eu-map.jpg" width="190" alt="3D Europe relief paper map with red yarn and yellow highlighter" /></td>
<td align="center"><img src="docs/images/showcase-cover.jpg" width="190" alt="Vertical 9:16 Reel cover" /></td>
</tr>
</table>

<details>
<summary><strong>Preview all 16 styles &amp; editorial sheets</strong> (<code>/dan-koe</code> · <code>/graph</code> · <code>/minimalistic-graphics</code> · paper-cuts)</summary>

<br />

| Skill | Style / Use Case |
| --- | --- |
| `anthropic` | Locked-horizon match-cut launch film with procedural shader worlds |
| `breakdown` | 3D exploded-view device teardown with leader lines and labels |
| `dan-koe` | Minimal B&amp;W branching line art with pulse ring and quiet caption |
| `graph` | Minimal line-graph drawing itself with a synced count-up stat |
| `kurzgesagt` | Flat-vector space/science explainer with glowing planets &amp; rounded labels |
| `low-poly` | PS1/N64 retro low-poly 3D with dithering and yellow captions |
| `map-route` | Clean 3D white city with animated route, pin drop, and ETA card |
| `minecraft` | Blocky voxel scene building itself block-by-block in Three.js |
| `minimalistic-graphics` | Minimal B&amp;W outlined steps with a hopping dot and orbit |
| `ps2` | Early-2000s PS2 open-world scene, wet neon streets, HUD, `MISSION PASSED` |
| `roblox` | Blocky rounded plastic character story with bright rooms &amp; 1-word captions |
| `sims` | 2004 life-sim cutaway house, floating crystal, glossy blue need bars |
| `stick-figure` | 9:16 cartoon stick-figure explainer timed word-by-word to voiceover |
| `vox` | Stop-motion paper-collage map explainer with red yarn, push-pins &amp; highlighter |
| `zach-3d-films` | 9:16 3D cartoon "what if" explainer short in Three.js (alias of `zach-d-films`) |
| `zach-d-films` | 9:16 3D cartoon "what if" explainer with slow-mo impacts &amp; force ripple |

<br />

![Torn-edge paper-cut cards](docs/images/vox-papercuts.jpg)
![dan-koe animation sheet](docs/images/style-dan-koe.jpg)
![graph animation sheet](docs/images/style-graph.jpg)
![minimalistic-graphics animation sheet](docs/images/style-minimalistic.jpg)

</details>

<img src="docs/images/animated-divider.svg" width="100%" alt="" />

## 📈 instagram-skills

<a href="instagram-skills/"><img src="docs/images/card-instagram.png" width="100%" alt="instagram-skills — 13 Instagram skills + ag-ig 3.3 MB Rust CLI" /></a>

**13 growth workflows paired with `ag-ig` (`3.3 MB` Rust binary) — zero runtime dependencies, up to `9.6×` faster than Python 3, `6/6` exact parity.** Score hooks, time beats, lint 125-char captions, strip AI slop, and rank outlier swipe files completely offline.

<p align="center">
  <img src="docs/images/cli-demo.gif" width="90%" alt="Animated terminal recording of ag-ig hookscore evaluating a Reel hook in 7.8ms and returning 94.8 STRONG" />
</p>

### Before / After (`ag-ig humanize` + `ag-ig detect`)

<table>
<tr>
<th width="50%">Before — <code>HUMAN SCORE 14.7 (FLAGGED)</code></th>
<th width="50%">After — <code>54.2 (REVIEW · +39.5 pts)</code></th>
</tr>
<tr>
<td valign="top">

```text
In today’s fast-paced world, let’s delve
into the game-changing landscape of AI
agents—it’s not just a tool, it’s a
revolutionary paradigm shift! Moreover,
seamlessly leverage cutting-edge
workflows to unlock your full potential
and elevate your content game.[ZWSP]
```

- **16 slop terms** · **7 fingerprint tells**
- `SLOP DENSITY: 0.0` · `FINGERPRINT: 0.0`

</td>
<td valign="top">

```text
Right now, let's look at the big market
of AI agents, it's not just a tool, it's
a revolutionary model shift! Also,
cleanly use new workflows to get your
full potential and improve your content
game.
```

- **23 machine artefacts removed** (`0` slop, `0` ZWSP)
- `SLOP DENSITY: 100.0` · `FINGERPRINT: 100.0` · `VOICE: 83.4`

</td>
</tr>
</table>

<details>
<summary><strong>All 13 Instagram skills &amp; <code>ag-ig</code> subcommands</strong></summary>

<br />

| Skill | Purpose | Companion Tool |
| --- | --- | --- |
| `ig-reel` | Idea → Reel (26 hook formulas, script, on-screen text, beat sheet) | `hookscore`, `beats`, `hooks.json` |
| `ig-viral` | Outlier ranking &amp; niche swipe file | `swipe` |
| `ig-caption` | 125-char truncation preview &amp; 5-hashtag cap linter | `caption` |
| `ig-carousel` | Cover, slide-by-slide copy &amp; `1080×1350` layout guidance | — |
| `ig-story` | Daily Story sequence, stickers &amp; DM funnel | — |
| `ig-profile` | 100-point 12-part rubric score &amp; bio/grid rewrites | `rubric.json` |
| `ig-plan` | Weekly calendar, formats, cadence &amp; engagement list | — |
| `ig-human` | Strips invisible chars, smart typography &amp; 154 slop terms | `humanize`, `detect`, `slop.json` |
| `ig-comment` | Comments on other creators' posts (9 archetypes) | — |
| `ig-reply` | Triage &amp; replies for comments under your own posts | — |
| `ig-dm` | Keyword delivery, warm first message, collab pitch &amp; follow-ups | — |
| `ig-repurpose` | Long video/podcast/newsletter → week of reels &amp; carousels | — |
| `ig-audit` | Post-mortem ranked by outlier multiple &amp; sends/reach | — |

| Command | Exit Codes |
| --- | --- |
| `ag-ig hookscore [file \| - \| --hook "..."] [--json]` | `0` STRONG (or top ≥ 50), `1` below threshold, `2` error |
| `ag-ig beats [file \| -] [--wpm 165] [--target <sec>]` | `0` ok, `2` empty/error |
| `ag-ig caption [file \| -] [--truncate 125] [--keywords "a,b"]` | `0` READY, `1` REVIEW/FIX |
| `ag-ig humanize [file \| -] [-o <file>] [--report] [--lexicon]` | `0` ok |
| `ag-ig detect [draft] [compare] [--lexicon] [--json]` | `0` PASS (`≥ 70`, min `≥ 55`), `1` REVIEW/FLAGGED |
| `ag-ig swipe <tsv> [--hooks] [--out <file.md>] [--json]` | `0` ok, `2` invalid input |

</details>

<img src="docs/images/animated-divider.svg" width="100%" alt="" />

## Stats &amp; Benchmarks

<p align="center">
  <img src="docs/images/repo-stats.png" width="100%" alt="Repository Stats Snapshot: 42 bundled skills, 3 Rust CLIs, 13.7x peak speedup, 3,624 lines of Rust, 154 slop terms" />
</p>

<p align="center">
  <img src="docs/images/benchmark-rust-vs-py.png" width="100%" alt="ag-lemo, ag-ig, and ag-yt Rust CLIs vs Python 3 wall-clock execution time benchmark chart" />
</p>

| Binary | Tool | Python 3 | Rust | Speedup | Parity Check |
| --- | --- | ---: | ---: | ---: | --- |
| `ag-lemo` | `srt` | `58.9 ms` | **`4.3 ms`** | **13.7×** | byte-for-byte identical SRT |
| `ag-ig` | `hookscore` | `75.3 ms` | **`7.8 ms`** | **9.6×** | `94.8 STRONG` |
| `ag-yt` | `title` | `49.3 ms` | **`5.1 ms`** | **9.6×** | `100/100` exact JSON match |
| `ag-ig` | `caption` | `64.7 ms` | **`9.9 ms`** | **6.5×** | `731c READY` |
| `ag-ig` | `beats` | `61.9 ms` | **`12.4 ms`** | **5.0×** | `127w / 46.18s` |
| `ag-yt` | `hookscore` | `53.6 ms` | **`16.8 ms`** | **3.2×** | `72 STRONG` exact JSON match |
| `ag-ig` | `detect` | `91.2 ms` | **`54.2 ms`** | **1.7×** | `84.4 PASS` |
| `ag-ig` | `humanize` / `swipe` | exact match | exact match | — | identical cleaned text / TSV rank |

<sub>Measured on Linux x86_64 (release binaries: <code>ag-ig 3.3 MB</code> · <code>ag-yt 2.7 MB</code> · <code>ag-lemo 1.1 MB</code>). Rust test suite: <code>cargo test --locked --manifest-path rust-cli/Cargo.toml</code> (<strong>13/13 passing</strong>).</sub>

<img src="docs/images/animated-divider.svg" width="100%" alt="" />

## How to Install

### Prerequisites

| Requirement | Needed For | Notes |
| --- | --- | --- |
| `git` + `bash` | Base install (all 42 skills) | macOS, Linux, or Windows (WSL / Git Bash) |
| `python3` (`3.11+`) | Python helpers &amp; media pipelines | Included on most systems |
| `node` (`20+`) + `ffmpeg` | Rendering video/animation suites | `ffmpeg 7+` recommended for `lemo-opuscar` |
| `zsh` | `docucast` setup script | Optional (`--docucast-check`) |
| `rustc` / `cargo` | Optional Rust CLIs (`ag-ig`, `ag-yt`, `ag-lemo`) | Only required if passing `--rust` |

### Step 1 — Clone &amp; Link All 42 Skills

```bash
git clone https://github.com/8toy/antigravity-skills.git ~/antigravity-skills
cd ~/antigravity-skills
bash install.sh
```

> Using a private fork or already logged into GitHub CLI? Clone with `gh repo clone 8toy/antigravity-skills ~/antigravity-skills`.

`install.sh` symlinks all **42 skills** (`lemo-opuscar`, `docucast`, 16 `animation-skills`, 13 `instagram-skills`, and 11 `youtube-skills`) into `~/.claude/skills/` and prints a quick-start usage guide with creator credit once complete.

### Step 2 — Install Optional Rust CLIs &amp; Suite Dependencies

Pick only the suites you plan to render or accelerate:

```bash
# Fast Rust CLIs (ag-ig 3.3 MB + ag-yt 2.7 MB + ag-lemo 1.1 MB)
bash install.sh --rust

# Everything in one command
bash install.sh --rust --lemo-deps --animation-setup --docucast-check
```

| Flag | Action |
| --- | --- |
| *(none)* | Symlinks all 42 skills into `~/.claude/skills/` (override with `SKILLS_DIR=/path`) |
| `--rust` | Builds `ag-ig` + `ag-yt` + `ag-lemo` in release mode and links all 3 into `~/.local/bin/` |
| `--lemo-deps` | Installs `lemo-opuscar` core packages (`three`, `playwright-core`, Chromium, Python venv) |
| `--animation-setup` | Installs `animation-skills` kit deps (`Three.js`, Playwright Chromium, GSAP) |
| `--animation-voice` | Same as `--animation-setup` plus optional ~1 GB local English voice models |
| `--docucast-check` | Runs `zsh docucast/scripts/setup.sh check` to verify local tools |
| `-h`, `--help` | Prints CLI usage and available flags |

> **PATH tip:** If `ag-ig`, `ag-yt`, or `ag-lemo` returns `command not found`, add `~/.local/bin` to your shell profile (`~/.bashrc` or `~/.zshrc`):
> ```bash
> export PATH="$HOME/.local/bin:$PATH"
> ```

### Step 3 — Custom Agent Folder (Optional)

Default install targets `~/.claude/skills/`. Override `SKILLS_DIR`, `IG_DIR`, or `YT_DIR` for any other `SKILL.md`-compatible agent:

```bash
# Custom skills directory (Antigravity, Codex, Cursor, Windsurf, etc.)
SKILLS_DIR="/path/to/your/agent/skills" bash install.sh

# Optional: copy voice profile templates
cp ~/antigravity-skills/instagram-skills/templates/voice.md ~/.claude/instagram/voice.md
cp ~/antigravity-skills/youtube-skills/templates/voice.md ~/.claude/youtube/voice.md
```

### Step 4 — Verify &amp; Run Your First Prompt

```bash
# Confirm all 42 skill symlinks exist (no broken links)
ls -1 ~/.claude/skills | wc -l
find ~/.claude/skills -maxdepth 1 -xtype l

# Test Rust CLIs (if installed with --rust)
ag-lemo check
ag-ig hookscore --hook "Stop calling Newton just the apple guy before you hear 1699."
ag-yt title --title "The Panama Papers Split Verdict of 2026" --thumb "28 FREE. \$83M."
```

Then trigger any suite directly in your agent chat:

```text
"/yt-script write a 4-minute documentary script on the Panama Papers"
"Make a 45-second film in the Watercolor Brush style about coffee"
"Make a 7-minute docucast documentary about the Panama Papers"
"/vox map explainer: why planes avoid Tibet"
"/ig-reel write a Reel about AI agents in 2027"
```

<details>
<summary><strong>Update &amp; Uninstall</strong></summary>

<br />

**Update to the latest version:**
```bash
cd ~/antigravity-skills && git pull && bash install.sh
# Add --rust if you also want to rebuild ag-ig, ag-yt, and ag-lemo
```

**Uninstall cleanly (keeps unrelated skills untouched):**
```bash
# Remove only symlinks pointing into ~/antigravity-skills
find ~/.claude/skills -maxdepth 1 -type l -lname "$HOME/antigravity-skills/*" -delete
rm -f ~/.local/bin/ag-ig ~/.local/bin/ag-yt ~/.local/bin/ag-lemo
rm -rf ~/antigravity-skills
```

</details>

---

## FAQ

<details>
<summary><strong>What was ported to Rust vs kept in native runtimes?</strong></summary>

`ag-ig` (`3.3 MB`) ports all 6 Instagram CLI tools (`hookscore`, `beats`, `caption`, `humanize`, `detect`, `swipe`). `ag-yt` (`2.7 MB`) ports YouTube hook scoring across 21 formulas (`hookscore`) and title + thumbnail pairing lint (`title`). `ag-lemo` (`1.1 MB`) ports the embedded 100-style index (`list`, `search`, `info`), environment checks (`check`), project scaffolding (`new`), and exact `core/render/srt.py` export/validation (`srt`). Browser/WebGL rendering (Playwright Chromium, Three.js, Remotion), `ffmpeg`, Whisper, and Kokoro remain in their native runtimes.

</details>

<details>
<summary><strong>Do I need Rust installed to use the skills?</strong></summary>

No — all skills work with Python 3 / Node.js directly. Passing `--rust` builds the optional `ag-ig`, `ag-yt`, and `ag-lemo` binaries for instant offline execution.

</details>

<details>
<summary><strong>Does this auto-post or scrape Instagram / YouTube?</strong></summary>

No. All Instagram and YouTube skills generate copy-ready outputs only; posting, uploads, and outreach remain manual (or via the platforms' own approved tools).

</details>

<details>
<summary><strong>Repository Layout</strong></summary>

```text
.
├── .github/workflows/ci.yml    # CI: cargo test --locked (13/13), 42 symlinks, README links
├── .gitattributes              # Vendored suites excluded; rust-cli/src/**/*.rs tracked
├── LICENSE                     # Root MIT License (packaging & Rust CLIs)
├── CONTRIBUTING.md             # PR workflow & local checks
├── install.sh                  # Unified installer (42 skills + optional --rust / --lemo-deps)
├── rust-cli/                   # Standalone Rust CLIs: ag-ig (3.3M) + ag-yt (2.7M) + ag-lemo (1.1M)
├── docs/images/                # Hero banner, animated SVGs, GIFs, pillar cards & charts
├── LICENSES/                   # Full upstream license texts (MIT, CC BY-NC 4.0, CC BY 4.0)
├── youtube-skills/             # 11 YouTube skills + stdlib Python tools (upstream, MIT)
├── lemo-opuscar/               # Lean 100-style pure-code film studio (CC BY-NC 4.0 docs / MIT code)
├── docucast/                   # Layered documentary suite (upstream, MIT)
├── animation-skills/           # 16 code-animated video styles + kit/ (upstream, MIT)
└── instagram-skills/           # 13 Instagram skills + stdlib Python tools (upstream, MIT)
```

</details>

<br />

<a href="https://t.me/PythonBotz">
  <img src="docs/images/footer-card.png" width="100%" alt="If these skills helped you ship faster, a Star means a lot. Curated by 8toy · t.me/PythonBotz · t.me/TagCost" />
</a>

<div align="center">
  <sub>
    <a href="https://github.com/8toy/antigravity-skills">GitHub</a> &nbsp;·&nbsp;
    <a href="https://t.me/PythonBotz">Telegram Channel (@PythonBotz)</a> &nbsp;·&nbsp;
    <a href="https://t.me/TagCost">Owner (@TagCost)</a> &nbsp;·&nbsp;
    <a href="CONTRIBUTING.md">Contributing</a>
  </sub>
</div>

---

## Upstream Credits &amp; Licenses

Each bundled upstream project retains its own original license and copyright notices under [`LICENSES/`](LICENSES/) and inside its suite folder:

- **`youtube-agent-skill`** — MIT License, Copyright (c) 2026 Jake Schincariol ([`LICENSES/youtube-agent-skill.MIT.txt`](LICENSES/youtube-agent-skill.MIT.txt)) · <https://github.com/Jakeschincariol/youtube-agent-skill>
  - **Changes made:** Bundled under `youtube-skills/`; added the standalone `ag-yt` Rust CLI companion (`rust-cli/src/yt/main.rs`) with 100% JSON parity and `install.sh` integration.
- **Lemo-Opuscar by Lemomo (LemoLab)** — <https://github.com/lemomo-ai/lemo-opuscar>
  - **Docs (`*.md`):** [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/) ([`LICENSES/lemo-opuscar-CC-BY-NC-4.0.txt`](LICENSES/lemo-opuscar-CC-BY-NC-4.0.txt))
  - **Code (`core/`, `tools/`, `plugin/`):** MIT License ([`LICENSES/lemo-opuscar-MIT.txt`](LICENSES/lemo-opuscar-MIT.txt))
  - **Full upstream notice:** [`LICENSES/lemo-opuscar.LICENSE.txt`](LICENSES/lemo-opuscar.LICENSE.txt) · upstream demo films/pictures (not bundled here) are [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) ([`LICENSES/lemo-opuscar-CC-BY-4.0.txt`](LICENSES/lemo-opuscar-CC-BY-4.0.txt))
  - **Contributed styles included:** *Memphis Diorama* by EianLu, in Lemo-Opuscar by Lemomo (LemoLab); *Crayon World 3D* by 2nd1st, in Lemo-Opuscar by Lemomo (LemoLab)
  - **Changes made:** Repackaged as a lean bundle without `styles/*/demo/`, `styleboard/`, `docs/`, or `poster.jpg`; added the standalone `ag-lemo` Rust CLI companion (`rust-cli/src/lemo/main.rs`) and `install.sh` integration.
- **`docucast`** — MIT License, Copyright (c) 2026 docucast contributors ([`LICENSES/docucast.MIT.txt`](LICENSES/docucast.MIT.txt)) · <https://github.com/rkstory1/docucast>
- **`claude-animation-skills`** — MIT License, Copyright (c) 2026 Artem Novitckii ([`LICENSES/claude-animation-skills.MIT.txt`](LICENSES/claude-animation-skills.MIT.txt)) · <https://github.com/artemnovitckii/claude-animation-skills>
- **`instagram-agent-skill`** — MIT License, Copyright (c) 2026 Jake Schincariol ([`LICENSES/instagram-agent-skill.MIT.txt`](LICENSES/instagram-agent-skill.MIT.txt)) · <https://github.com/Jakeschincariol/instagram-agent-skill>

Repository packaging (`README.md`, `install.sh`, `CONTRIBUTING.md`, `.gitignore`, `.gitattributes`, CI workflow), custom showcase graphics, and the `rust-cli/` binaries (`ag-ig`, `ag-yt`, `ag-lemo`) are licensed under the **MIT License** ([`LICENSE`](LICENSE)).
