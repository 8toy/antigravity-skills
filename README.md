<div align="center">

<a href="https://github.com/8toy/antigravity-skills">
  <img src="docs/images/hero-banner.png" width="100%" alt="antigravity-skills — 30 Documentary, Code-Animation & Instagram Agent Skills with standalone Rust CLI (ag-ig)" />
</a>

<br />

<p>
  <a href="https://github.com/8toy/antigravity-skills/actions/workflows/ci.yml"><img src="https://github.com/8toy/antigravity-skills/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="rust-cli/"><img src="https://img.shields.io/badge/CLI-Rust_1.100-F59E0B?style=flat&logo=rust&logoColor=white" alt="Rust CLI" /></a>
  <a href="#skill-catalog"><img src="https://img.shields.io/badge/skills-30-38BDF8?style=flat" alt="30 skills" /></a>
  <a href="LICENSES/"><img src="https://img.shields.io/badge/license-MIT-10B981?style=flat" alt="MIT License" /></a>
  <a href="https://t.me/PythonBotz"><img src="https://img.shields.io/badge/channel-PythonBotz-26A5E4?style=flat&logo=telegram&logoColor=white" alt="Telegram Channel" /></a>
  <a href="https://t.me/TagCost"><img src="https://img.shields.io/badge/owner-%40TagCost-26A5E4?style=flat&logo=telegram&logoColor=white" alt="Owner @TagCost" /></a>
</p>

<p>
  <strong>One clone. One symlink installer. 30 production creator skills + a <code>3.3 MB</code> Rust CLI.</strong><br />
  Go from raw topic to layered documentary, code-animated Reel, linted caption, and DM delivery kit.
</p>

<p>
  <a href="#highlights"><strong>Highlights</strong></a> &nbsp;·&nbsp;
  <a href="#showcase"><strong>Showcase</strong></a> &nbsp;·&nbsp;
  <a href="#quickstart"><strong>Quickstart</strong></a> &nbsp;·&nbsp;
  <a href="#benchmarks"><strong>Benchmarks</strong></a> &nbsp;·&nbsp;
  <a href="#ag-ig-rust-cli"><strong>Rust CLI</strong></a> &nbsp;·&nbsp;
  <a href="#skill-catalog"><strong>30 Skills</strong></a> &nbsp;·&nbsp;
  <a href="#faq"><strong>FAQ</strong></a> &nbsp;·&nbsp;
  <a href="#community"><strong>Community</strong></a>
</p>

</div>

---

## Highlights

<table>
<tr>
<td width="33%" valign="top">

<h3>Documentaries</h3>
<p><strong><code>docucast/</code></strong> — 1 full pipeline</p>
<p>Builds multi-layer story documentaries with painted plates, transparent cut-outs, kinetic captions, code-synthesized SFX/music, and Remotion rendering.</p>

</td>
<td width="33%" valign="top">

<h3>Code Animations</h3>
<p><strong><code>animation-skills/</code></strong> — 16 styles</p>
<p>Ready-to-render <code>/vox</code> paper maps, <code>/graph</code> count-ups, <code>/dan-koe</code> line art, <code>/kurzgesagt</code> explainers, 3D <code>/breakdown</code> teardowns, and more in Three.js &amp; GSAP.</p>

</td>
<td width="33%" valign="top">

<h3>Instagram + Rust CLI</h3>
<p><strong><code>instagram-skills/</code></strong> — 13 skills</p>
<p>Hook scoring, beat timing, 125-char caption linting, slop removal, and swipe files — backed by <strong><code>ag-ig</code></strong>, a zero-runtime-dep Rust binary up to <strong>9.6× faster</strong>.</p>

</td>
</tr>
</table>

> **Why symlinks?** `install.sh` symlinks each skill instead of copying folders, so relative assets keep working out of the box (`animation-skills/skills/*/build.py` → `../../kit`, `swipe.py` → `../ig-reel/hooks.json`).

---

## Showcase

Real `1080×1920` output built end-to-end by combining `docucast`, `animation-skills`, and `instagram-skills`.

<table>
<tr>
<th align="center" width="70%">15-Frame Reel Storyboard</th>
<th align="center" width="30%">9:16 Cover</th>
</tr>
<tr>
<td align="center"><img src="docs/images/showcase-reel-grid.jpg" width="100%" alt="15-frame storyboard combining docucast plates, Vox paper-cuts, and animated charts" /></td>
<td align="center"><img src="docs/images/showcase-cover.jpg" width="100%" alt="Vertical 9:16 Reel cover" /></td>
</tr>
</table>

<table>
<tr>
<th align="center" width="34%">3D Paper Map (<code>/vox</code>)</th>
<th align="center" width="66%">Editorial Torn Paper-Cut Cards</th>
</tr>
<tr>
<td align="center"><img src="docs/images/style-vox-eu-map.jpg" width="100%" alt="3D Europe relief paper map with red yarn and yellow highlighter" /></td>
<td align="center"><img src="docs/images/vox-papercuts.jpg" width="100%" alt="Torn-edge paper-cut cards with push-pins and highlighter accents" /></td>
</tr>
</table>

<details>
<summary><strong>Preview minimal code-animated style sheets</strong> (<code>/dan-koe</code> · <code>/graph</code> · <code>/minimalistic-graphics</code>)</summary>

<br />

**`/dan-koe`** — minimal branching line art
![dan-koe animation sheet](docs/images/style-dan-koe.jpg)

**`/graph`** — self-drawing curve with synced count-up value
![graph animation sheet](docs/images/style-graph.jpg)

**`/minimalistic-graphics`** — rising steps with hopping dot and orbit
![minimalistic-graphics animation sheet](docs/images/style-minimalistic.jpg)

</details>

---

## Quickstart

Get all 30 skills wired up in under 60 seconds:

```bash
# 1. Clone and symlink all 30 skills into ~/.claude/skills/
git clone https://github.com/8toy/antigravity-skills.git ~/antigravity-skills
cd ~/antigravity-skills
bash install.sh

# 2. (Optional) Compile the standalone ag-ig Rust CLI → ~/.local/bin/ag-ig
bash install.sh --rust
```

### Installer Flags

| Flag | What it does |
| --- | --- |
| *(none)* | Symlinks all 30 skills into `~/.claude/skills/` (override with `SKILLS_DIR=/path`) |
| `--rust` | Builds `rust-cli/` in release mode (`3.3 MB` stripped) and links `~/.local/bin/ag-ig` |
| `--animation-setup` | Installs Three.js, Playwright Chromium, and GSAP into `animation-skills/kit/` |
| `--animation-voice` | Same as above, plus optional ~1 GB local English Kokoro/Parakeet voice models |
| `--docucast-check` | Runs `zsh docucast/scripts/setup.sh check` |

### Try It Immediately

Call any skill by name or slash style inside your assistant prompt:

```text
"Make a docucast documentary about how UPI works"
"/vox map explainer: why planes avoid Tibet"
"/graph stat animation: 13.5% to 32.5% from 2024 to 2026"
"/ig-reel write a Reel about AI agents in 2027"
"/ig-caption lint my caption and check the 125-char cut"
"/ig-repurpose this script into 3 Reels, then build /graph + /vox beats"
```

---

## How It Fits Together

```mermaid
flowchart LR
    T["Topic / Brief"] --> R["Research & Fact Log<br/>docucast/facts.md"]
    R --> S["Script, Hooks & Lint<br/>ag-ig (Rust) / ig-*"]
    S --> A["Code Animations<br/>/vox · /graph · /dan-koe · 13 more"]
    S --> D["Layered Plates & Audio<br/>docucast sfx.py · music.py"]
    A --> V["Final Video<br/>9:16 Reel / 16:9 Doc (-14 LUFS)"]
    D --> V
    S --> K["Publishing Kit<br/>Caption · Stories · DMs · Replies"]
```

---

## Benchmarks

`ag-ig` is a standalone **`3.3 MB`** Rust 1.100 port of all six Python 3 Instagram CLI scripts with `hooks.json` and `slop.json` embedded via `include_str!` — zero runtime dependencies, **6/6 exact output parity**.

<p align="center">
  <img src="docs/images/benchmark-rust-vs-py.png" width="100%" alt="ag-ig Rust vs Python 3 wall-clock execution time benchmark chart" />
</p>

| Tool | Python 3 | Rust (`ag-ig`) | Speedup | Verified Output |
| --- | ---: | ---: | ---: | --- |
| `hookscore` | `75.3 ms` | **`7.8 ms`** | **9.6×** | `94.8 STRONG` |
| `caption` | `64.7 ms` | **`9.9 ms`** | **6.5×** | `731c READY` |
| `beats` | `61.9 ms` | **`12.4 ms`** | **5.0×** | `127w / 46.18s` |
| `detect` | `91.2 ms` | **`54.2 ms`** | **1.7×** | `84.4 PASS` |
| `humanize` | exact match | exact match | — | identical cleaned text |
| `swipe` | exact match | exact match | — | `35.0x Nobody Tells You` |

<sub>Measured on Linux x86_64 against the bundled stdlib Python 3 scripts on identical inputs.</sub>

---

## `ag-ig` Rust CLI

### Real Terminal Output

```text
$ ag-ig hookscore --hook "Stop using AI like a 2024 chatbot before 2027 starts."

HOOK SCORE
==============================================================
  "Stop using AI like a 2024 chatbot before 2027 starts."

  LENGTH        ######################## 100.0
                10 words, 53 chars, ~3.6s spoken (want 5-12 words)
  SPECIFICITY   ######################## 100.0
                2 concrete marker(s): 2024, 2027
  STAKES        ######################## 100.0
                2 tension marker(s): before, stop
  FRONTLOAD     ######################## 100.0
                payload at word 1
  ADDRESS       ######################..  90.0
                imperative opener ("stop")
--------------------------------------------------------------
  HOOK SCORE    #######################.  94.8   STRONG
```

<details>
<summary><strong>Caption linter sample output</strong> (<code>ag-ig caption</code>)</summary>

```text
$ printf "In 2027, AI agents won't just answer questions. They'll click buttons, send emails, and run workflows while you sleep.\n\nComment AGENTS and I'll send the full checklist.\n\n#aiagents #2027tech #automation" \
  | ag-ig caption - --keywords "AI agents,2027"

CAPTION LINT  ·  201 / 2200 chars  ·  3 hashtags  ·  1 ask(s)
==============================================================

  WHAT THE FEED SHOWS
  +------------------------------------------------------+
  | In 2027, AI agents won't just answer questions.      |
  | They'll click buttons, send emails, and run          |
  | workflows while you sleep.                           |
  |                                                      |
  | Comme                                                |
  +-------------------------------------------- ... more +

  PASS  LENGTH            201 / 2200 characters
  PASS  FIRST LINE        118 characters, lands whole
  PASS  HOOK IS CONCRETE  2 number(s) or name(s) in the visible window
  PASS  HASHTAGS          3 tag(s): #aiagents #2027tech #automation
  PASS  TAG PLACEMENT     tags are below the fold
  PASS  LINKS             no dead links in the body
  PASS  ONE ASK           one call to action: comment a keyword
  PASS  EMOJI             0 emoji, 0.0 per 100 characters
  PASS  SEARCH TERMS      2/2 present, 2 in the visible window
--------------------------------------------------------------
  VERDICT  READY
```

</details>

<details>
<summary><strong>Subcommands, flags, exit codes &amp; tests</strong></summary>

<br />

| Command | Input | Key Flags | Exit Codes |
| --- | --- | --- | --- |
| `ag-ig hookscore` | file / `-` / `--hook "..."` | `--hook`, `--json` | `0` STRONG (or top ≥ 50), `1` below threshold, `2` error |
| `ag-ig beats` | script file / `-` | `--wpm 165`, `--target <sec>`, `--json` | `0` ok, `2` empty/error |
| `ag-ig caption` | caption file / `-` | `--truncate 125`, `--keywords "a,b"`, `--json` | `0` READY, `1` REVIEW/FIX |
| `ag-ig humanize` | draft file / `-` | `-o <file>`, `--report`, `--lexicon`, `--json` | `0` ok |
| `ag-ig detect` | draft `[compare]` / `-` | `--lexicon`, `--json` | `0` PASS (`≥ 70`, min `≥ 55`), `1` REVIEW/FLAGGED |
| `ag-ig swipe` | TSV file / `-` | `--hooks`, `--out <file.md>`, `--json` | `0` ok, `2` invalid input |

```bash
# Override embedded data at runtime
ag-ig humanize draft.txt -o clean.txt --report --lexicon custom-slop.json
ag-ig swipe captured.tsv --hooks custom-hooks.json --out ~/.claude/instagram/swipe.md

# Build & run unit tests (5/5 passing in CI)
cargo build --release --manifest-path rust-cli/Cargo.toml
cargo test --locked --manifest-path rust-cli/Cargo.toml
```

</details>

---

## Skill Catalog

<details open>
<summary><strong><code>docucast/</code> — Layered Documentary Pipeline (1 skill)</strong></summary>

<br />

Builds story documentaries from separated layers (painted background plate, transparent cut-outs, blurred foreground element, atmospheric light/dust, kinetic type) under a continuously moving camera, paired with code-synthesized SFX/music (`sfx.py`, `music.py`) and Remotion rendering.

```bash
zsh docucast/scripts/setup.sh check       # Verify prerequisites
zsh docucast/scripts/setup.sh install     # Install Remotion kit & Python venv
zsh docucast/scripts/setup.sh new 001-topic
```

Full spec: [`docucast/SKILL.md`](docucast/SKILL.md)

</details>

<details>
<summary><strong><code>animation-skills/</code> — Code-Animated Video Styles (16 skills)</strong></summary>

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

</details>

<details>
<summary><strong><code>instagram-skills/</code> — Instagram Content &amp; Growth (13 skills)</strong></summary>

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
| `ig-human` | Strips invisible chars, smart typography &amp; 154 slop terms + 5-check panel | `humanize`, `detect`, `slop.json` |
| `ig-comment` | Comments on other creators' posts (9 archetypes) | — |
| `ig-reply` | Triage &amp; replies for comments under your own posts | — |
| `ig-dm` | Keyword delivery, warm first message, collab pitch &amp; two follow-ups | — |
| `ig-repurpose` | Long video/podcast/newsletter → week of reels &amp; carousels | — |
| `ig-audit` | Post-mortem ranked by outlier multiple &amp; sends/reach | — |

**Optional voice profile:** copy `instagram-skills/templates/voice.md` to `~/.claude/instagram/voice.md` and customize it.

</details>

---

## FAQ

<details>
<summary><strong>Do I need Rust installed to use the skills?</strong></summary>

No. All 13 Instagram skills work out of the box with stdlib Python 3. Passing `--rust` to `install.sh` builds the optional `ag-ig` binary for faster offline linting and zero Python startup overhead.

</details>

<details>
<summary><strong>Does this auto-post, scrape, or automate DMs on Instagram?</strong></summary>

No. All Instagram skills generate copy-ready scripts, captions, comments, and DM templates only. Posting and outreach stay manual (or through Instagram's own approved tools).

</details>

<details>
<summary><strong>Are <code>detect</code> and <code>hookscore</code> connected to cloud AI detectors?</strong></summary>

No. Both run 100% offline using local heuristics and embedded lexicons (`slop.json` / `hooks.json`). Treat their scores as fast pre-flight checks, not external detector APIs or view guarantees.

</details>

<details>
<summary><strong>What hardware is needed for WebGL / Remotion rendering?</strong></summary>

Core tools need only Git, Bash, and Python 3.9+. Headless Chromium WebGL scenes (`vox`, `anthropic`, 3D styles) and Remotion renders work on CPU-only machines, though GPU acceleration makes them significantly faster.

</details>

---

## Repository Layout

```text
.
├── .github/workflows/ci.yml    # CI: cargo test --locked, symlink test, README link check
├── .gitattributes              # Linguist rules: vendored suites excluded, Rust/Shell tracked
├── install.sh                  # Unified symlink installer + optional --rust & usage guide
├── rust-cli/                   # Standalone Rust CLI (ag-ig v0.1.0) — zero runtime deps
├── docs/images/                # Hero banner, benchmark chart & verified render showcase
├── LICENSES/                   # Full MIT license texts for all bundled upstream projects
├── docucast/                   # Layered documentary suite (upstream, MIT)
├── animation-skills/           # 16 code-animated video styles + kit/ (upstream, MIT)
└── instagram-skills/           # 13 Instagram skills + stdlib Python tools (upstream, MIT)
```

---

## Community

<div align="center">

If this toolkit saves you editing or scripting time, consider starring the repo and joining the Telegram community.

<br />

| Platform | Handle / Link |
| --- | --- |
| **Telegram Channel** | [t.me/PythonBotz](https://t.me/PythonBotz) |
| **Owner / Contact** | [t.me/TagCost](https://t.me/TagCost) |
| **GitHub Repo** | [github.com/8toy/antigravity-skills](https://github.com/8toy/antigravity-skills) |

Maintained and packaged by **8toy** ([@TagCost](https://t.me/TagCost) · [@PythonBotz](https://t.me/PythonBotz)).

</div>

---

## Upstream Credits & Licenses

This repository bundles three upstream open-source projects, each licensed under the **MIT License**. Original copyright and permission notices remain intact inside each suite directory and under [`LICENSES/`](LICENSES/):

- **`docucast`** — MIT License, Copyright (c) 2026 docucast contributors ([`LICENSES/docucast.MIT.txt`](LICENSES/docucast.MIT.txt)) · <https://github.com/rkstory1/docucast>
- **`claude-animation-skills`** — MIT License, Copyright (c) 2026 Artem Novitckii ([`LICENSES/claude-animation-skills.MIT.txt`](LICENSES/claude-animation-skills.MIT.txt)) · <https://github.com/artemnovitckii/claude-animation-skills>
- **`instagram-agent-skill`** — MIT License, Copyright (c) 2026 Jake Schincariol ([`LICENSES/instagram-agent-skill.MIT.txt`](LICENSES/instagram-agent-skill.MIT.txt)) · <https://github.com/Jakeschincariol/instagram-agent-skill>

Repository packaging (`README.md`, `install.sh`, `.gitignore`, `.gitattributes`, CI workflow), showcase documentation, and the `rust-cli/` (`ag-ig`) Rust port of the MIT-licensed `instagram-agent-skill` CLI tools are licensed under the MIT License.
