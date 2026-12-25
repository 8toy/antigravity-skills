# antigravity-skills

A unified, one-command toolkit combining **30 creator & video-production skills** into a single repository — covering **layered story documentaries**, **code-animated Reels/Shorts**, and **Instagram content, linting & growth** — with every relative path preserved and original MIT licenses intact.

---

## Visual Showcase (Built With All 3 Suites Together)

A real `1080×1920` Instagram Reel assembled end-to-end using **`docucast`**, **`animation-skills`** (`/vox`, `/dan-koe`, `/graph`, `/minimalistic-graphics`), and **`instagram-skills`** (`ig-reel`, `ig-human`, `ig-caption`, `ig-dm`, `ig-story`, `ig-reply`).

| Full 15-Frame Storyboard | Cover Frame (`9:16`) |
| :---: | :---: |
| <img src="docs/images/showcase-reel-grid.jpg" width="600" alt="15-frame Reel storyboard combining docucast, Vox paper-cuts, and animation skills" /> | <img src="docs/images/showcase-cover.jpg" width="230" alt="9:16 vertical Reel cover frame" /> |

### `/vox` 3D Paper-Map & Editorial Paper-Cutouts

| Stop-Motion 3D Paper Map (`/vox`) | Torn Scissor-Edge Paper-Cut Cards |
| :---: | :---: |
| <img src="docs/images/style-vox-eu-map.jpg" width="260" alt="Vox style 3D Europe relief paper map with red yarn and yellow highlighter" /> | <img src="docs/images/vox-papercuts.jpg" width="520" alt="Editorial torn-paper cutout cards with push-pins and highlighter marks" /> |

### Code-Animated Style Sheets (`animation-skills/`)

**`/dan-koe`** — minimal branching line art (`one dot → tree`):

![dan-koe branching animation sheet](docs/images/style-dan-koe.jpg)

**`/graph`** — smooth curve drawing itself with synced count-up stat:

![graph stat animation sheet](docs/images/style-graph.jpg)

**`/minimalistic-graphics`** — rising steps with hopping dot and orbit:

![minimalistic-graphics steps animation sheet](docs/images/style-minimalistic.jpg)

---

## Repository Layout

```text
antigravity-skills/
├── README.md
├── install.sh                  # Symlinks all 30 skills into ~/.claude/skills/
├── docs/images/                # Reference showcase screenshots for this README
├── LICENSES/                   # Preserved full MIT license texts for all 3 suites
│   ├── docucast.MIT.txt
│   ├── claude-animation-skills.MIT.txt
│   └── instagram-agent-skill.MIT.txt
├── docucast/                   # Layered plate-and-cut-out documentary pipeline
│   ├── SKILL.md
│   ├── references/
│   ├── scripts/
│   └── templates/
├── animation-skills/           # 16 code-animated video styles + shared kit/
│   ├── kit/                    # anim.py, words.py, setup.sh, fonts, package.json
│   ├── skills/                 # 16 styles (anthropic ... zach-d-films)
│   └── docs/
├── instagram-skills/           # 13 Instagram content, linting & growth skills
│   ├── skills/                 # ig-reel ... ig-audit (pure Python 3 stdlib tools)
│   └── templates/voice.md
└── rust-cli/                   # Standalone single-binary Rust CLI (ag-ig) for all 6 IG tools
    ├── Cargo.toml
    └── src/                    # Embeds hooks.json & slop.json at compile time
```

> **Path integrity:** Always install with `install.sh` symlinks instead of copying single skill folders out of the repo. Animation styles resolve `../../kit`, and `instagram-skills/skills/ig-viral/swipe.py` resolves `../ig-reel/hooks.json`.

---

## Quick Install

```bash
git clone https://github.com/8toy/antigravity-skills.git ~/antigravity-skills
cd ~/antigravity-skills

# Link all 30 skills into ~/.claude/skills/
bash install.sh

# Optional: build the fast single-binary Rust CLI (ag-ig) -> ~/.local/bin/ag-ig
bash install.sh --rust

# Optional: install Three.js, Playwright Chromium & GSAP for animation-skills
bash install.sh --animation-setup

# Optional: also download ~1 GB local English Kokoro/Parakeet voice models
bash install.sh --animation-voice

# Optional: check docucast prerequisites (zsh, ffmpeg, Node, Python venv)
bash install.sh --docucast-check
```

Override the symlink target anytime with `SKILLS_DIR=/custom/path bash install.sh`.

For **Instagram voice personalization**, copy `instagram-skills/templates/voice.md` to `~/.claude/instagram/voice.md` and fill it in (or ask your assistant to infer it from 3 sample reels/captions).

---

## Fast Rust CLI (`rust-cli/` — `ag-ig`)

All 6 Instagram stdlib tools are also ported to a standalone **`3.3 MB`** stripped Rust binary (`ag-ig`) with `hooks.json` and `slop.json` embedded via `include_str!` (zero Python runtime required, `--lexicon` / `--hooks` still supported for overrides):

```bash
cd rust-cli && cargo build --release
./target/release/ag-ig hookscore --hook "Stop using AI like a 2024 chatbot before 2027 starts."
./target/release/ag-ig beats script.txt --target 40
./target/release/ag-ig caption caption.txt --keywords "AI agents 2027,agentic AI,AI safety"
./target/release/ag-ig humanize draft.txt --report
./target/release/ag-ig detect draft.txt
./target/release/ag-ig swipe captured.tsv --out swipe.md
```

**Measured Parity & Speed (exact same outputs verified 6/6 on Linux x86_64):**

| Tool | Python 3 | Rust (`ag-ig`) | Verified Output |
| --- | ---: | ---: | --- |
| `hookscore` | `75.3 ms` | **`7.8 ms`** | `94.8 STRONG` |
| `beats` | `61.9 ms` | **`12.4 ms`** | `127w / 46.18s` |
| `caption` | `64.7 ms` | **`9.9 ms`** | `731c READY` |
| `detect` | `91.2 ms` | **`54.2 ms`** | `84.4 PASS` |
| `humanize` | exact match | exact match | identical text |
| `swipe` | exact match | exact match | `35.0x Nobody Tells You` |

---

## Included Skills (30 Total)

### 1. Documentary Pipeline (`docucast/` — 1 skill)

End-to-end layered story documentary workflow: sourced `facts.md`, spoken script, word-timed camera specs (background plate + transparent cut-outs + blurred foreground + light/dust + bold type), code-synthesized SFX & music beds (`sfx.py`, `music.py`), Remotion rendering, and `-14 LUFS` broadcast mixing.

- Check prerequisites: `zsh docucast/scripts/setup.sh check`
- Install Remotion kit & Python venv: `zsh docucast/scripts/setup.sh install`
- Scaffold a new film: `zsh docucast/scripts/setup.sh new 001-my-topic`
- Full workflow doc: [`docucast/SKILL.md`](docucast/SKILL.md)

### 2. Code-Animated Video Toolkit (`animation-skills/` — 16 styles)

Every style under `animation-skills/skills/<name>/` renders MP4 clips from code via the shared `animation-skills/kit/`.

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

All 6 Python CLI tools use **Python 3 stdlib only** — no extra installs, no network, no scraping, and no auto-posting (every skill outputs copy-ready text).

| Skill | Purpose / Included Tools |
| --- | --- |
| `ig-reel` | Idea → Reel (26 hook formulas, script, on-screen text, beat sheet) — `hookscore.py`, `beats.py`, `hooks.json` |
| `ig-viral` | Outlier ranking & niche swipe file — `swipe.py` |
| `ig-caption` | 125-char `... more` truncation preview & 5-hashtag linter — `caption.py` |
| `ig-carousel` | Swipe post cover, slide copy & `1080×1350` layout guidance |
| `ig-story` | Daily Story sequence, stickers & DM funnel |
| `ig-profile` | 100-point 12-part rubric score & bio/grid rewrites — `rubric.json` |
| `ig-plan` | Weekly calendar, formats, timing & engagement accounts |
| `ig-human` | Strips invisible chars, em dashes & 154 slop terms + 5-check panel — `humanize.py`, `detect.py`, `slop.json` |
| `ig-comment` | Comments on other creators' posts (9 types, no generic emoji spam) |
| `ig-reply` | Triage & replies for comments on your own posts |
| `ig-dm` | Keyword delivery, warm first message, collab pitch & two follow-ups |
| `ig-repurpose` | Long video/podcast/newsletter → week of reels & carousels |
| `ig-audit` | Insights post-mortem ranked by outlier multiple & sends/reach |

---

## End-to-End Combo Workflow

1. **Research & Script:** Log verified claims in `docucast` `facts.md` → draft & rank 3 hooks with `hookscore.py` → pace with `beats.py` → clean & score with `humanize.py` + `detect.py`.
2. **Visuals:** Render animated beats with `animation-skills` (`/vox` paper map, `/graph` stat curve, `/dan-koe` / `/minimalistic-graphics` transitions) and composite them with `docucast` layered plates, cut-outs, and editorial paper-cuts.
3. **Audio:** Generate SFX and ambient music beds via `docucast/scripts/sfx.py` and `music.py`, duck under voiceover, and master to `-14.0 LUFS`.
4. **Publishing Kit:** Lint captions with `caption.py`, then prepare Story polls, keyword DM replies, and follow-ups using `ig-story`, `ig-dm`, and `ig-reply`.

---

## Requirements

- **Core:** Git, Bash, Python 3.9+ (all Instagram CLI scripts need nothing else).
- **Animation rendering:** Node.js, `ffmpeg`, Three.js, Playwright Chromium, GSAP (`bash install.sh --animation-setup`).
- **Docucast rendering:** `zsh`, `ffmpeg`, Node.js, Remotion, Python venv (`docucast/scripts/setup.sh`).

---

## Credits & Licenses

This repository bundles three upstream open-source projects, each licensed under the **MIT License**. Original copyright and permission notices are preserved in each suite directory and in [`LICENSES/`](LICENSES/):

- **`docucast`** — MIT License, Copyright (c) 2026 docucast contributors ([`LICENSES/docucast.MIT.txt`](LICENSES/docucast.MIT.txt)) — <https://github.com/rkstory1/docucast>
- **`claude-animation-skills`** — MIT License, Copyright (c) 2026 Artem Novitckii ([`LICENSES/claude-animation-skills.MIT.txt`](LICENSES/claude-animation-skills.MIT.txt)) — <https://github.com/artemnovitckii/claude-animation-skills>
- **`instagram-agent-skill`** — MIT License, Copyright (c) 2026 Jake Schincariol ([`LICENSES/instagram-agent-skill.MIT.txt`](LICENSES/instagram-agent-skill.MIT.txt)) — <https://github.com/Jakeschincariol/instagram-agent-skill>

Repository wrapper files (`README.md`, `install.sh`, `.gitignore`), the `rust-cli/` (`ag-ig`) Rust port of the MIT-licensed `instagram-agent-skill` tools, and showcase documentation are maintained in this repository under the MIT License.
