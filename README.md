<div align="center">

# antigravity-skills

**30 creator, animation, documentary & Instagram skills in one unified toolkit — plus a standalone Rust CLI (`ag-ig`).**

[![CI](https://github.com/8toy/antigravity-skills/actions/workflows/ci.yml/badge.svg)](https://github.com/8toy/antigravity-skills/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/CLI-Rust_1.100-orange?logo=rust)](rust-cli/)
[![Skills](https://img.shields.io/badge/Skills-30_Included-blue)](#included-skills-30-total)
[![License](https://img.shields.io/badge/License-MIT-green)](LICENSES/)
[![Telegram Channel](https://img.shields.io/badge/Telegram-PythonBotz-26A5E4?logo=telegram&logoColor=white)](https://t.me/PythonBotz)
[![Owner](https://img.shields.io/badge/Owner-%40TagCost-26A5E4?logo=telegram&logoColor=white)](https://t.me/TagCost)

[**Visual Showcase**](#visual-showcase) · [**Quick Install**](#quick-install) · [**Usage Guide**](#how-to-use-after-install) · [**Rust CLI (`ag-ig`)**](#fast-rust-cli-rust-cli--ag-ig) · [**All 30 Skills**](#included-skills-30-total) · [**Community**](#maintainer--community)

</div>

---

## Overview

`antigravity-skills` brings three complementary open-source creator workflows together into one clean repository with a single installer, verified showcase media, CI checks, and a compiled **Rust CLI (`ag-ig`)** that replaces Python startup overhead for the six Instagram analysis/linting tools.

- **Documentaries (`docucast/`)** — layered plate-and-cut-out storytelling pipeline with sourced facts, synthesized SFX/music, and `-14 LUFS` audio mixing.
- **Code-Animated Videos (`animation-skills/`)** — 16 renderable reel/short styles powered by a shared Three.js, GSAP, and Playwright Chromium kit.
- **Instagram Content & Growth (`instagram-skills/`)** — 13 skills covering Reel scripting, hooks, captions, humanizing, carousels, stories, DMs, replies, and audits.
- **Standalone Rust CLI (`rust-cli/` → `ag-ig`)** — single **`3.3 MB`** stripped binary embedding `hooks.json` and `slop.json` at compile time, verified at **6/6 exact output parity** with the Python tools (up to **9.6× faster**).

---

## Visual Showcase

A real `1080×1920` Instagram Reel assembled end-to-end by combining **`docucast`**, **`animation-skills`** (`/vox`, `/dan-koe`, `/graph`, `/minimalistic-graphics`), and **`instagram-skills`** (`ig-reel`, `ig-human`, `ig-caption`, `ig-dm`, `ig-story`, `ig-reply`).

| Full 15-Frame Storyboard | Cover Frame (`9:16`) |
| :---: | :---: |
| <img src="docs/images/showcase-reel-grid.jpg" width="600" alt="15-frame Reel storyboard combining docucast, Vox paper-cuts, and animation skills" /> | <img src="docs/images/showcase-cover.jpg" width="225" alt="9:16 vertical Reel cover frame" /> |

### `/vox` 3D Paper-Map & Editorial Paper-Cutouts

| Stop-Motion 3D Paper Map (`/vox`) | Torn Scissor-Edge Paper-Cut Cards |
| :---: | :---: |
| <img src="docs/images/style-vox-eu-map.jpg" width="255" alt="Vox style 3D Europe relief paper map with red yarn and yellow highlighter" /> | <img src="docs/images/vox-papercuts.jpg" width="520" alt="Editorial torn-paper cutout cards with push-pins and highlighter marks" /> |

### Code-Animated Style Sheets (`animation-skills/`)

| Style | Preview |
| :--- | :--- |
| **`/dan-koe`** | ![dan-koe branching animation sheet](docs/images/style-dan-koe.jpg) |
| **`/graph`** | ![graph stat animation sheet](docs/images/style-graph.jpg) |
| **`/minimalistic-graphics`** | ![minimalistic-graphics steps animation sheet](docs/images/style-minimalistic.jpg) |

---

## Quick Install

```bash
git clone https://github.com/8toy/antigravity-skills.git ~/antigravity-skills
cd ~/antigravity-skills

# Link all 30 skills into ~/.claude/skills/ and print the quick-start guide
bash install.sh

# Optional: build the 3.3 MB Rust CLI (ag-ig) and link to ~/.local/bin/ag-ig
bash install.sh --rust

# Optional: install Three.js, Playwright Chromium & GSAP for animation-skills
bash install.sh --animation-setup

# Optional: also download ~1 GB local English Kokoro/Parakeet voice models
bash install.sh --animation-voice

# Optional: check docucast prerequisites (zsh, ffmpeg, Node, Python venv)
bash install.sh --docucast-check
```

- Override the symlink directory anytime: `SKILLS_DIR=/custom/path bash install.sh`
- `install.sh` automatically prints an interactive **post-install usage guide** once setup completes.
- For **Instagram voice personalization**, copy `instagram-skills/templates/voice.md` to `~/.claude/instagram/voice.md` and fill it in (or generate it from 3 sample reels/captions).

> **Keep path integrity intact:** Install via `install.sh` symlinks instead of copying single skill folders out of the repo. Animation styles resolve `../../kit`, and `instagram-skills/skills/ig-viral/swipe.py` resolves `../ig-reel/hooks.json`.

---

## How to Use After Install

Mention any skill name or `/style` command directly in your assistant prompt:

| Suite | Example Prompts |
| --- | --- |
| **Documentaries** | `"Make a docucast documentary about how UPI works"` |
| **Animations** | `"/vox map explainer: why planes avoid Tibet"` · `"/graph stat animation: 13.5% to 32.5%"` · `"/dan-koe line art: one choice, then the next"` |
| **Instagram** | `"/ig-reel write a Reel about AI agents in 2027"` · `"/ig-caption lint my caption"` · `"/ig-human strip AI slop from this draft"` |
| **Combined** | `"/ig-repurpose this documentary into 3 Reels, then build /graph and /vox clips plus a linted /ig-caption"` |

---

## Fast Rust CLI (`rust-cli/` — `ag-ig`)

All 6 Instagram analysis/linting tools are ported to a standalone **`3.3 MB`** stripped Rust binary (`ag-ig`) with zero runtime dependencies (`hooks.json` and `slop.json` are embedded via `include_str!`; pass `--hooks` or `--lexicon` to override).

```bash
# Build & install locally via installer (or: cd rust-cli && cargo build --release)
bash install.sh --rust

# Run directly from anywhere
ag-ig hookscore --hook "Stop using AI like a 2024 chatbot before 2027 starts."
ag-ig beats script.txt --target 40
ag-ig caption caption.txt --keywords "AI agents 2027,agentic AI,AI safety"
ag-ig humanize draft.txt --report
ag-ig detect draft.txt
ag-ig swipe captured.tsv --out ~/.claude/instagram/swipe.md
```

**Measured Parity & Speed (Linux x86_64 — 6/6 exact output match):**

| Tool | Python 3 | Rust (`ag-ig`) | Speedup | Verified Output |
| --- | ---: | ---: | ---: | --- |
| `hookscore` | `75.3 ms` | **`7.8 ms`** | **9.6×** | `94.8 STRONG` |
| `beats` | `61.9 ms` | **`12.4 ms`** | **5.0×** | `127w / 46.18s` |
| `caption` | `64.7 ms` | **`9.9 ms`** | **6.5×** | `731c READY` |
| `detect` | `91.2 ms` | **`54.2 ms`** | **1.7×** | `84.4 PASS` |
| `humanize` | match | match | — | identical cleaned text |
| `swipe` | match | match | — | `35.0x Nobody Tells You` |

---

## Included Skills (30 Total)

### 1. Documentary Pipeline (`docucast/` — 1 skill)

Layered story documentary pipeline: verified `facts.md`, spoken script, word-timed camera specs (background plate + transparent cut-outs + blurred foreground + light/dust + bold type), code-synthesized SFX & music beds (`sfx.py`, `music.py`), Remotion rendering, and `-14 LUFS` audio mixing.

- Check prerequisites: `zsh docucast/scripts/setup.sh check`
- Install Remotion kit & Python venv: `zsh docucast/scripts/setup.sh install`
- Scaffold a new project: `zsh docucast/scripts/setup.sh new 001-my-topic`
- Full documentation: [`docucast/SKILL.md`](docucast/SKILL.md)

### 2. Code-Animated Video Toolkit (`animation-skills/` — 16 styles)

| Skill | Style / Best For |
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

### 3. Instagram Content & Growth (`instagram-skills/` — 13 skills)

All 6 companion CLI tools run with **zero external dependencies** (in Python 3 stdlib **or** the compiled Rust binary `ag-ig`). Copy-ready outputs only — no scraping, no auto-posting.

| Skill | Purpose / Companion Tools |
| --- | --- |
| `ig-reel` | Idea → Reel (26 hook formulas, script, on-screen text, beat sheet) — `hookscore`, `beats`, `hooks.json` |
| `ig-viral` | Outlier ranking & niche swipe file — `swipe` |
| `ig-caption` | 125-char `... more` truncation preview & 5-hashtag linter — `caption` |
| `ig-carousel` | Swipe post cover, slide copy & `1080×1350` layout guidance |
| `ig-story` | Daily Story sequence, stickers & DM funnel |
| `ig-profile` | 100-point 12-part rubric score & bio/grid rewrites — `rubric.json` |
| `ig-plan` | Weekly calendar, formats, timing & engagement accounts |
| `ig-human` | Strips invisible chars, em dashes & 154 slop terms + 5-check panel — `humanize`, `detect`, `slop.json` |
| `ig-comment` | Thoughtful comments on other creators' posts (9 types) |
| `ig-reply` | Triage & replies for comments under your own posts |
| `ig-dm` | Keyword delivery, warm first DM, collab pitch & two follow-ups |
| `ig-repurpose` | Long video/podcast/newsletter → week of reels & carousels |
| `ig-audit` | Insights post-mortem ranked by outlier multiple & sends/reach |

---

## Repository Layout

```text
antigravity-skills/
├── .github/workflows/ci.yml    # Automated cargo test, install.sh & link checks
├── .gitattributes              # Marks bundled upstream suites as vendored for Linguist
├── README.md
├── install.sh                  # Unified installer + post-install usage guide
├── docs/images/                # Reference showcase screenshots
├── LICENSES/                   # Full preserved MIT license texts
├── rust-cli/                   # Standalone Rust CLI (ag-ig) — Cargo.toml + src/
├── docucast/                   # Layered documentary pipeline (SKILL.md, scripts, templates)
├── animation-skills/           # 16 code-animated video styles + shared kit/
└── instagram-skills/           # 13 Instagram skills + templates/voice.md
```

---

## Maintainer & Community

<div align="center">

| Channel | Link |
| :--- | :--- |
| **Telegram Channel** | [t.me/PythonBotz](https://t.me/PythonBotz) |
| **Owner / Contact** | [t.me/TagCost](https://t.me/TagCost) |
| **GitHub** | [github.com/8toy/antigravity-skills](https://github.com/8toy/antigravity-skills) |

</div>

Packaging, `rust-cli/` (`ag-ig`), `install.sh`, CI workflow, and visual showcase maintained by **8toy** ([@TagCost](https://t.me/TagCost) · [@PythonBotz](https://t.me/PythonBotz)).

---

## Upstream Credits & Licenses

This repository bundles three upstream open-source projects, each licensed under the **MIT License**. Original copyright and permission notices are preserved inside each suite directory and in [`LICENSES/`](LICENSES/):

- **`docucast`** — MIT License, Copyright (c) 2026 docucast contributors ([`LICENSES/docucast.MIT.txt`](LICENSES/docucast.MIT.txt)) — <https://github.com/rkstory1/docucast>
- **`claude-animation-skills`** — MIT License, Copyright (c) 2026 Artem Novitckii ([`LICENSES/claude-animation-skills.MIT.txt`](LICENSES/claude-animation-skills.MIT.txt)) — <https://github.com/artemnovitckii/claude-animation-skills>
- **`instagram-agent-skill`** — MIT License, Copyright (c) 2026 Jake Schincariol ([`LICENSES/instagram-agent-skill.MIT.txt`](LICENSES/instagram-agent-skill.MIT.txt)) — <https://github.com/Jakeschincariol/instagram-agent-skill>

Repository wrapper files (`README.md`, `install.sh`, `.gitignore`, `.gitattributes`, CI workflow), the `rust-cli/` (`ag-ig`) Rust port of the MIT-licensed `instagram-agent-skill` CLI tools, and showcase documentation are licensed under the MIT License.
