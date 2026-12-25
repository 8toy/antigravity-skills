<div align="center">

<h1>antigravity-skills</h1>

<p>Unified bundle of 30 video, animation, and Instagram agent skills with a standalone Rust CLI (<code>ag-ig</code>).</p>

<p>
  <a href="https://github.com/8toy/antigravity-skills/actions/workflows/ci.yml"><img src="https://github.com/8toy/antigravity-skills/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="rust-cli/"><img src="https://img.shields.io/badge/CLI-Rust_1.100-000000?style=flat&logo=rust&logoColor=white" alt="Rust CLI" /></a>
  <a href="#skill-catalog"><img src="https://img.shields.io/badge/skills-30-1f6feb?style=flat" alt="30 skills" /></a>
  <a href="LICENSES/"><img src="https://img.shields.io/badge/license-MIT-2ea043?style=flat" alt="MIT License" /></a>
  <a href="https://t.me/PythonBotz"><img src="https://img.shields.io/badge/channel-PythonBotz-26A5E4?style=flat&logo=telegram&logoColor=white" alt="Telegram Channel" /></a>
  <a href="https://t.me/TagCost"><img src="https://img.shields.io/badge/owner-%40TagCost-26A5E4?style=flat&logo=telegram&logoColor=white" alt="Owner @TagCost" /></a>
</p>

<p>
  <a href="#architecture">Architecture</a> &nbsp;·&nbsp;
  <a href="#showcase">Showcase</a> &nbsp;·&nbsp;
  <a href="#installation">Installation</a> &nbsp;·&nbsp;
  <a href="#ag-ig-rust-cli">Rust CLI</a> &nbsp;·&nbsp;
  <a href="#skill-catalog">Skills</a> &nbsp;·&nbsp;
  <a href="#limitations">Limitations</a> &nbsp;·&nbsp;
  <a href="#community">Community</a>
</p>

</div>

---

`antigravity-skills` packages three open-source creator toolkits behind one symlink installer, CI verification, and a compiled **`3.3 MB` Rust binary (`ag-ig`)** that implements all six Instagram analysis and linting tools with zero runtime dependencies.

| Component | Path | Count | Runtime |
| --- | --- | ---: | --- |
| **Rust CLI (`ag-ig`)** | [`rust-cli/`](rust-cli/) | 6 subcommands | Standalone binary (Rust 1.100, embedded JSON) |
| **Documentaries** | [`docucast/`](docucast/) | 1 pipeline | `zsh`, `ffmpeg`, Node.js, Remotion, Python venv |
| **Code Animations** | [`animation-skills/`](animation-skills/) | 16 styles | Node.js, `ffmpeg`, Three.js, GSAP, Playwright Chromium |
| **Instagram Suite** | [`instagram-skills/`](instagram-skills/) | 13 skills | Markdown prompts + stdlib Python 3 (or `ag-ig`) |

---

## Architecture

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

All relative paths inside the bundled suites stay intact because `install.sh` creates **symlinks** instead of copying individual folders:
- `animation-skills/skills/<style>/build.py` resolves `../../kit`
- `instagram-skills/skills/ig-viral/swipe.py` resolves `../ig-reel/hooks.json`

---

## Showcase

Sample `1080×1920` output produced end-to-end by combining `docucast`, `animation-skills`, and `instagram-skills`.

| 15-Frame Storyboard | Cover (`9:16`) |
| :---: | :---: |
| <img src="docs/images/showcase-reel-grid.jpg" width="600" alt="15-frame storyboard combining docucast plates, Vox paper-cuts, and animated charts" /> | <img src="docs/images/showcase-cover.jpg" width="220" alt="Vertical 9:16 Reel cover" /> |

| Stop-Motion 3D Paper Map (`/vox`) | Editorial Torn Paper-Cut Cards |
| :---: | :---: |
| <img src="docs/images/style-vox-eu-map.jpg" width="250" alt="3D Europe relief paper map with red yarn and yellow highlighter" /> | <img src="docs/images/vox-papercuts.jpg" width="520" alt="Torn-edge paper-cut cards with push-pins and highlighter accents" /> |

<details>
<summary><strong>Preview code-animated style sheets</strong> (<code>/dan-koe</code>, <code>/graph</code>, <code>/minimalistic-graphics</code>)</summary>

<br />

**`/dan-koe`** — minimal branching line art
![dan-koe animation sheet](docs/images/style-dan-koe.jpg)

**`/graph`** — self-drawing curve with synced count-up value
![graph animation sheet](docs/images/style-graph.jpg)

**`/minimalistic-graphics`** — rising steps with hopping dot and orbit
![minimalistic-graphics animation sheet](docs/images/style-minimalistic.jpg)

</details>

---

## Installation

```bash
git clone https://github.com/8toy/antigravity-skills.git ~/antigravity-skills
cd ~/antigravity-skills
bash install.sh
```

`install.sh` symlinks all 30 skills into `~/.claude/skills/` and prints a quick-start usage guide.

| Flag | Action |
| --- | --- |
| *(none)* | Symlinks all 30 skills into `~/.claude/skills/` (override with `SKILLS_DIR=/path`) |
| `--rust` | Runs `cargo build --release` on `rust-cli/` and links `~/.local/bin/ag-ig` |
| `--animation-setup` | Installs Three.js, Playwright Chromium, and GSAP into `animation-skills/kit/` |
| `--animation-voice` | Same as `--animation-setup`, plus optional ~1 GB local English Kokoro/Parakeet models |
| `--docucast-check` | Runs `zsh docucast/scripts/setup.sh check` |

**Optional voice profile:** Copy `instagram-skills/templates/voice.md` to `~/.claude/instagram/voice.md` and populate it (or derive it from three existing scripts/captions).

### Usage

Reference any skill name or style directly in your assistant prompt:

```text
"Make a docucast documentary about how UPI works"
"/vox map explainer: why planes avoid Tibet"
"/graph stat animation: 13.5% to 32.5% from 2024 to 2026"
"/ig-reel write a Reel about AI agents in 2027"
"/ig-caption lint my caption and check the 125-char cut"
"/ig-repurpose this script into 3 Reels, then build /graph + /vox beats"
```

---

## `ag-ig` Rust CLI

[`rust-cli/`](rust-cli/) is a standalone **`3.3 MB`** stripped binary porting all six Instagram CLI tools. `hooks.json` and `slop.json` are embedded via `include_str!`; pass `--hooks` or `--lexicon` to override at runtime.

```bash
bash install.sh --rust
# or build directly:
cargo build --release --manifest-path rust-cli/Cargo.toml
```

### Subcommands & Exit Codes

| Command | Input | Key Flags | Exit Codes |
| --- | --- | --- | --- |
| `ag-ig hookscore` | file / `-` / `--hook "..."` | `--hook`, `--json` | `0` STRONG (or top ≥ 50), `1` below threshold, `2` error |
| `ag-ig beats` | script file / `-` | `--wpm 165`, `--target <sec>`, `--json` | `0` ok, `2` empty/error |
| `ag-ig caption` | caption file / `-` | `--truncate 125`, `--keywords "a,b"`, `--json` | `0` READY, `1` REVIEW/FIX |
| `ag-ig humanize` | draft file / `-` | `-o <file>`, `--report`, `--lexicon`, `--json` | `0` ok |
| `ag-ig detect` | draft `[compare]` / `-` | `--lexicon`, `--json` | `0` PASS (`≥ 70`, min `≥ 55`), `1` REVIEW/FLAGGED |
| `ag-ig swipe` | TSV file / `-` | `--hooks`, `--out <file.md>`, `--json` | `0` ok, `2` invalid input |

### Examples

```bash
ag-ig hookscore --hook "Stop using AI like a 2024 chatbot before 2027 starts."
ag-ig beats script.txt --wpm 175 --target 40
ag-ig caption caption.txt --keywords "AI agents 2027,agentic AI,AI safety"
ag-ig humanize draft.txt -o clean.txt --report
ag-ig detect draft.txt clean.txt
ag-ig swipe captured.tsv --out ~/.claude/instagram/swipe.md
```

### Benchmarks (Parity Verified 6/6)

Measured on Linux x86_64 against the bundled Python 3 stdlib scripts on identical inputs:

| Tool | Python 3 | Rust (`ag-ig`) | Speedup | Output Check |
| --- | ---: | ---: | ---: | --- |
| `hookscore` | `75.3 ms` | **`7.8 ms`** | **9.6×** | `94.8 STRONG` |
| `beats` | `61.9 ms` | **`12.4 ms`** | **5.0×** | `127w / 46.18s` |
| `caption` | `64.7 ms` | **`9.9 ms`** | **6.5×** | `731c READY` |
| `detect` | `91.2 ms` | **`54.2 ms`** | **1.7×** | `84.4 PASS` |
| `humanize` | exact match | exact match | — | identical text |
| `swipe` | exact match | exact match | — | `35.0x Nobody Tells You` |

Run tests:

```bash
cargo test --locked --manifest-path rust-cli/Cargo.toml
```

---

## Skill Catalog

<details open>
<summary><strong><code>docucast/</code> — Layered Documentary Pipeline (1 skill)</strong></summary>

<br />

Builds story documentaries from separated visual layers (painted background plate, transparent cut-outs, blurred foreground element, atmospheric light/dust, kinetic type) under a continuously moving camera, paired with code-synthesized SFX/music (`sfx.py`, `music.py`) and Remotion rendering.

- Prerequisite check: `zsh docucast/scripts/setup.sh check`
- Install Remotion kit & Python venv: `zsh docucast/scripts/setup.sh install`
- Create a project: `zsh docucast/scripts/setup.sh new 001-topic`
- Specification: [`docucast/SKILL.md`](docucast/SKILL.md)

</details>

<details>
<summary><strong><code>animation-skills/</code> — Code-Animated Video Styles (16 skills)</strong></summary>

<br />

| Skill | Visual Style / Use Case |
| --- | --- |
| `anthropic` | Locked-horizon match-cut launch film with procedural shader worlds |
| `breakdown` | 3D exploded-view device teardown with leader lines and labels |
| `dan-koe` | Minimal B&W branching line art with pulse ring and quiet caption |
| `graph` | Minimal line-graph drawing itself with a synced count-up stat |
| `kurzgesagt` | Flat-vector space/science explainer with glowing planets & rounded labels |
| `low-poly` | PS1/N64 retro low-poly 3D with dithering and yellow captions |
| `map-route` | Clean 3D white city with animated route, pin drop, and ETA card |
| `minecraft` | Blocky voxel scene building itself block-by-block in Three.js |
| `minimalistic-graphics` | Minimal B&W outlined steps with a hopping dot and orbit |
| `ps2` | Early-2000s PS2 open-world scene, wet neon streets, HUD, `MISSION PASSED` |
| `roblox` | Blocky rounded plastic character story with bright rooms & 1-word captions |
| `sims` | 2004 life-sim cutaway house, floating crystal, glossy blue need bars |
| `stick-figure` | 9:16 cartoon stick-figure explainer timed word-by-word to voiceover |
| `vox` | Stop-motion paper-collage map explainer with red yarn, push-pins & highlighter |
| `zach-3d-films` | 9:16 3D cartoon "what if" explainer short in Three.js (alias of `zach-d-films`) |
| `zach-d-films` | 9:16 3D cartoon "what if" explainer with slow-mo impacts & force ripple |

</details>

<details>
<summary><strong><code>instagram-skills/</code> — Instagram Content & Growth (13 skills)</strong></summary>

<br />

| Skill | Purpose | Companion Tool |
| --- | --- | --- |
| `ig-reel` | Idea → Reel (26 hook formulas, script, on-screen text, beat sheet) | `hookscore`, `beats`, `hooks.json` |
| `ig-viral` | Outlier ranking & niche swipe file | `swipe` |
| `ig-caption` | 125-char truncation preview & 5-hashtag cap linter | `caption` |
| `ig-carousel` | Cover, slide-by-slide copy & `1080×1350` layout guidance | — |
| `ig-story` | Daily Story sequence, stickers & DM funnel | — |
| `ig-profile` | 100-point 12-part rubric score & bio/grid rewrites | `rubric.json` |
| `ig-plan` | Weekly calendar, formats, cadence & engagement list | — |
| `ig-human` | Strips invisible chars, smart typography & 154 slop terms + 5-check panel | `humanize`, `detect`, `slop.json` |
| `ig-comment` | Comments on other creators' posts (9 archetypes) | — |
| `ig-reply` | Triage & replies for comments under your own posts | — |
| `ig-dm` | Keyword delivery, warm first message, collab pitch & two follow-ups | — |
| `ig-repurpose` | Long video/podcast/newsletter → week of reels & carousels | — |
| `ig-audit` | Post-mortem ranked by outlier multiple & sends/reach | — |

</details>

---

## Repository Structure

```text
.
├── .github/workflows/ci.yml    # CI: cargo test --locked, install.sh symlinks, README links
├── .gitattributes              # Marks bundled upstream suites as vendored for Linguist
├── install.sh                  # Unified installer with optional --rust & post-install guide
├── rust-cli/                   # Standalone Rust CLI (ag-ig) — Cargo.toml, Cargo.lock, src/
├── docs/images/                # Reference showcase screenshots
├── LICENSES/                   # Full MIT license texts for all bundled upstream projects
├── docucast/                   # Layered documentary suite (upstream, MIT)
├── animation-skills/           # 16 code-animated video styles + kit/ (upstream, MIT)
└── instagram-skills/           # 13 Instagram skills + stdlib Python tools (upstream, MIT)
```

---

## Requirements & Limitations

- **Core tools:** Git, Bash, Python 3.9+, and (optional) Rust toolchain (`cargo`) to compile `ag-ig`.
- **Rendering:** Headless Chromium / WebGL scenes (`vox`, `anthropic`, 3D styles, Remotion) are significantly slower on CPU-only machines without a GPU.
- **No automated posting or scraping:** All Instagram skills generate copy-ready outputs only; posting, commenting, and outreach remain manual (or via Instagram's own approved keyword-reply tools).
- **Local heuristics only:** `detect` / `humanize` and `hookscore` run offline on local rules — they are not third-party AI detector APIs or view predictors.

---

## Community

| Platform | Link |
| --- | --- |
| **Telegram Channel** | [t.me/PythonBotz](https://t.me/PythonBotz) |
| **Owner / Contact** | [t.me/TagCost](https://t.me/TagCost) |
| **Repository** | [github.com/8toy/antigravity-skills](https://github.com/8toy/antigravity-skills) |

Maintained and packaged by **8toy** ([@TagCost](https://t.me/TagCost) · [@PythonBotz](https://t.me/PythonBotz)).

---

## Upstream Credits & Licenses

This repository bundles three upstream open-source projects, each licensed under the **MIT License**. Original copyright and permission notices are preserved inside each suite directory and under [`LICENSES/`](LICENSES/):

- **`docucast`** — MIT License, Copyright (c) 2026 docucast contributors ([`LICENSES/docucast.MIT.txt`](LICENSES/docucast.MIT.txt)) · <https://github.com/rkstory1/docucast>
- **`claude-animation-skills`** — MIT License, Copyright (c) 2026 Artem Novitckii ([`LICENSES/claude-animation-skills.MIT.txt`](LICENSES/claude-animation-skills.MIT.txt)) · <https://github.com/artemnovitckii/claude-animation-skills>
- **`instagram-agent-skill`** — MIT License, Copyright (c) 2026 Jake Schincariol ([`LICENSES/instagram-agent-skill.MIT.txt`](LICENSES/instagram-agent-skill.MIT.txt)) · <https://github.com/Jakeschincariol/instagram-agent-skill>

Repository packaging (`README.md`, `install.sh`, `.gitignore`, `.gitattributes`, CI workflow), showcase documentation, and the `rust-cli/` (`ag-ig`) Rust port of the MIT-licensed `instagram-agent-skill` CLI tools are licensed under the MIT License.
