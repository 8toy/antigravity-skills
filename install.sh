#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SKILLS_DIR="${SKILLS_DIR:-$HOME/.claude/skills}"
IG_DIR="${IG_DIR:-$HOME/.claude/instagram}"
YT_DIR="${YT_DIR:-$HOME/.claude/youtube}"

WITH_ANIM_SETUP=0
WITH_ANIM_VOICE=0
WITH_DOCUCAST_CHECK=0
WITH_LEMO_DEPS=0
WITH_RUST=0

# Safe ANSI colors only when stdout is an interactive terminal
if [ -t 1 ]; then
  BOLD=$'\033[1m'
  CYAN=$'\033[36m'
  GREEN=$'\033[32m'
  YELLOW=$'\033[33m'
  DIM=$'\033[2m'
  RESET=$'\033[0m'
else
  BOLD=""; CYAN=""; GREEN=""; YELLOW=""; DIM=""; RESET=""
fi

for arg in "$@"; do
  case "$arg" in
    --animation-setup) WITH_ANIM_SETUP=1 ;;
    --animation-voice) WITH_ANIM_SETUP=1; WITH_ANIM_VOICE=1 ;;
    --docucast-check)  WITH_DOCUCAST_CHECK=1 ;;
    --lemo-deps)       WITH_LEMO_DEPS=1 ;;
    --rust)            WITH_RUST=1 ;;
    -h|--help)
      cat <<'EOF'
Usage: bash install.sh [options]

Links all 5 skill suites (lemo-opuscar, docucast, 16 animation styles, 13 Instagram skills,
11 YouTube skills) into ~/.claude/skills/ (override with SKILLS_DIR=/path).

Options:
  --rust              Build rust-cli (ag-ig + ag-lemo + ag-yt) release binaries and link to ~/.local/bin/
  --lemo-deps         Install lemo-opuscar core Node/Playwright/Python packages
  --animation-setup   Install animation-skills kit deps (Three.js, Playwright Chromium, GSAP)
  --animation-voice   Same as --animation-setup plus optional ~1 GB local English voice models
  --docucast-check    Run docucast/scripts/setup.sh check to verify local tools
  -h, --help          Show this help
EOF
      exit 0
      ;;
    *)
      echo "Unknown option: $arg" >&2
      exit 1
      ;;
  esac
done

mkdir -p "$SKILLS_DIR" "$IG_DIR" "$YT_DIR"

echo "${BOLD}${CYAN}==> Installing antigravity-skills (42 skills)${RESET}"

# 1. docucast (1 skill)
ln -sfn "$ROOT/docucast" "$SKILLS_DIR/docucast"
echo "  ${GREEN}✓${RESET} linked /docucast"

# 2. lemo-opuscar (1 skill covering 100 code-rendered film styles)
ln -sfn "$ROOT/lemo-opuscar/plugin/skills/lemo-opuscar" "$SKILLS_DIR/lemo-opuscar"
echo "  ${GREEN}✓${RESET} linked /lemo-opuscar"

# 3. animation-skills (16 styles; relative ../../kit paths stay intact via symlink)
ANIM_COUNT=0
for d in "$ROOT/animation-skills/skills"/*; do
  [ -d "$d" ] || continue
  name="$(basename "$d")"
  ln -sfn "$d" "$SKILLS_DIR/$name"
  echo "  ${GREEN}✓${RESET} linked /$name"
  ANIM_COUNT=$((ANIM_COUNT + 1))
done

# 4. instagram-skills (13 skills; sibling ../ig-reel paths stay intact)
IG_COUNT=0
for d in "$ROOT/instagram-skills/skills"/ig-*; do
  [ -d "$d" ] || continue
  name="$(basename "$d")"
  ln -sfn "$d" "$SKILLS_DIR/$name"
  echo "  ${GREEN}✓${RESET} linked /$name"
  IG_COUNT=$((IG_COUNT + 1))
done

# 5. youtube-skills (11 skills)
YT_COUNT=0
for d in "$ROOT/youtube-skills/skills"/yt-*; do
  [ -d "$d" ] || continue
  name="$(basename "$d")"
  ln -sfn "$d" "$SKILLS_DIR/$name"
  echo "  ${GREEN}✓${RESET} linked /$name"
  YT_COUNT=$((YT_COUNT + 1))
done

TOTAL_COUNT=$((2 + ANIM_COUNT + IG_COUNT + YT_COUNT))

if [ "$WITH_ANIM_SETUP" -eq 1 ]; then
  echo ""
  echo "${BOLD}${CYAN}==> Setting up animation-skills kit...${RESET}"
  if [ "$WITH_ANIM_VOICE" -eq 1 ]; then
    bash "$ROOT/animation-skills/kit/setup.sh" --voice
  else
    bash "$ROOT/animation-skills/kit/setup.sh"
  fi
fi

if [ "$WITH_DOCUCAST_CHECK" -eq 1 ]; then
  echo ""
  echo "${BOLD}${CYAN}==> Checking docucast prerequisites...${RESET}"
  zsh "$ROOT/docucast/scripts/setup.sh" check || true
fi

if [ "$WITH_LEMO_DEPS" -eq 1 ]; then
  echo ""
  echo "${BOLD}${CYAN}==> Installing lemo-opuscar core deps...${RESET}"
  LEMO_OPUSCAR_HOME="$ROOT/lemo-opuscar" sh "$ROOT/lemo-opuscar/plugin/skills/lemo-opuscar/scripts/setup.sh" deps
fi

RUST_LINKED=0
if [ "$WITH_RUST" -eq 1 ]; then
  echo ""
  echo "${BOLD}${CYAN}==> Building Rust CLIs (ag-ig + ag-lemo + ag-yt)...${RESET}"
  cargo build --release --manifest-path "$ROOT/rust-cli/Cargo.toml"
  mkdir -p "$HOME/.local/bin"
  ln -sfn "$ROOT/rust-cli/target/release/ag-ig" "$HOME/.local/bin/ag-ig"
  ln -sfn "$ROOT/rust-cli/target/release/ag-lemo" "$HOME/.local/bin/ag-lemo"
  ln -sfn "$ROOT/rust-cli/target/release/ag-yt" "$HOME/.local/bin/ag-yt"
  RUST_LINKED=1
  echo "  ${GREEN}✓${RESET} linked $HOME/.local/bin/ag-ig"
  echo "  ${GREEN}✓${RESET} linked $HOME/.local/bin/ag-lemo"
  echo "  ${GREEN}✓${RESET} linked $HOME/.local/bin/ag-yt"
fi

cat <<EOF

${BOLD}${GREEN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
  Installation Complete  ·  ${TOTAL_COUNT} skills linked to ${SKILLS_DIR}
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${RESET}

${BOLD}HOW TO USE${RESET}
  ${CYAN}1. Lemo-Opuscar (100 film styles in code)${RESET}
     "Make a 45-second film in the Watercolor Brush style about coffee"
     "Make a Satellite Briefing explainer about Mumbai"
     ${DIM}Setup:${RESET} export LEMO_OPUSCAR_HOME="$ROOT/lemo-opuscar"
            sh "$ROOT/lemo-opuscar/plugin/skills/lemo-opuscar/scripts/setup.sh" deps

  ${CYAN}2. Documentaries (docucast)${RESET}
     "Make a docucast documentary about the Panama Papers"
     ${DIM}Setup check:${RESET} zsh "$ROOT/docucast/scripts/setup.sh" check

  ${CYAN}3. Code-Animated Reels/Shorts (16 styles)${RESET}
     "/vox map explainer: why planes avoid Tibet"
     "/graph stat animation: 13.5% to 32.5% from 2024 to 2026"
     "/dan-koe minimal line art: one choice, then the next"

  ${CYAN}4. Instagram Growth & Writing (13 skills)${RESET}
     "/ig-reel write a Reel about AI agents in 2027"
     "/ig-caption lint my caption and check the 125-char cut"
     "/ig-human strip AI slop and score my draft"
     ${DIM}Optional voice profile:${RESET} copy "$ROOT/instagram-skills/templates/voice.md"
                             to "$IG_DIR/voice.md"

  ${CYAN}5. YouTube Studio & Scripts (11 skills)${RESET}
     "/yt-script panama papers"
     "/yt-package lint my title and thumbnail pairing"
     "/yt-chapters validate chapters from my transcript"
     ${DIM}Optional voice profile:${RESET} copy "$ROOT/youtube-skills/templates/voice.md"
                             to "$YT_DIR/voice.md"

  ${CYAN}6. Fast Rust CLIs (ag-ig + ag-lemo + ag-yt)${RESET}
EOF

if [ "$RUST_LINKED" -eq 1 ]; then
  echo "     ${GREEN}✓ Installed at:${RESET} $HOME/.local/bin/{ag-ig,ag-lemo,ag-yt}"
else
  echo "     ${YELLOW}Tip:${RESET} run 'bash install.sh --rust' to compile ag-ig, ag-lemo & ag-yt"
fi

cat <<EOF
     ag-lemo search "paper"
     ag-lemo srt cues.json out.srt --check
     ag-ig hookscore --hook "Stop using AI like a 2024 chatbot before 2027 starts."
     ag-yt hookscore --hook "Stop believing Einstein failed math before you see his 1896 report card."
     ag-yt title --title "The Panama Papers Split Verdict of 2026" --thumb "28 FREE. \$83M."

${BOLD}──────────────────────────────────────────────────────────────────────${RESET}
  ${BOLD}Packaged & Maintained by 8toy${RESET}
  ${CYAN}Telegram Channel:${RESET} https://t.me/PythonBotz
  ${CYAN}Owner / Contact :${RESET} https://t.me/TagCost
  ${CYAN}Repository      :${RESET} https://github.com/8toy/antigravity-skills
  ${DIM}Upstream licenses preserved in LICENSES/ (MIT + CC BY-NC 4.0 for Lemo-Opuscar docs).${RESET}
${BOLD}──────────────────────────────────────────────────────────────────────${RESET}

EOF
