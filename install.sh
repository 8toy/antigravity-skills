#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SKILLS_DIR="${SKILLS_DIR:-$HOME/.claude/skills}"
IG_DIR="${IG_DIR:-$HOME/.claude/instagram}"

WITH_ANIM_SETUP=0
WITH_ANIM_VOICE=0
WITH_DOCUCAST_CHECK=0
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
    --rust)            WITH_RUST=1 ;;
    -h|--help)
      cat <<'EOF'
Usage: bash install.sh [options]

Links all 3 skill suites (docucast, 16 animation styles, 13 Instagram skills)
into ~/.claude/skills/ (override with SKILLS_DIR=/path).

Options:
  --animation-setup   Install animation-skills kit deps (Three.js, Playwright Chromium, GSAP)
  --animation-voice   Same as --animation-setup plus optional ~1 GB local English voice models
  --docucast-check    Run docucast/scripts/setup.sh check to verify local tools
  --rust              Build rust-cli (ag-ig) release binary and link to ~/.local/bin/ag-ig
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

mkdir -p "$SKILLS_DIR" "$IG_DIR"

echo "${BOLD}${CYAN}==> Installing antigravity-skills (30 skills)${RESET}"

# 1. docucast (1 skill)
ln -sfn "$ROOT/docucast" "$SKILLS_DIR/docucast"
echo "  ${GREEN}✓${RESET} linked /docucast"

# 2. animation-skills (16 styles; relative ../../kit paths stay intact via symlink)
ANIM_COUNT=0
for d in "$ROOT/animation-skills/skills"/*; do
  [ -d "$d" ] || continue
  name="$(basename "$d")"
  ln -sfn "$d" "$SKILLS_DIR/$name"
  echo "  ${GREEN}✓${RESET} linked /$name"
  ANIM_COUNT=$((ANIM_COUNT + 1))
done

# 3. instagram-skills (13 skills; sibling ../ig-reel paths stay intact)
IG_COUNT=0
for d in "$ROOT/instagram-skills/skills"/ig-*; do
  [ -d "$d" ] || continue
  name="$(basename "$d")"
  ln -sfn "$d" "$SKILLS_DIR/$name"
  echo "  ${GREEN}✓${RESET} linked /$name"
  IG_COUNT=$((IG_COUNT + 1))
done

TOTAL_COUNT=$((1 + ANIM_COUNT + IG_COUNT))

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

RUST_LINKED=0
if [ "$WITH_RUST" -eq 1 ]; then
  echo ""
  echo "${BOLD}${CYAN}==> Building Rust CLI (ag-ig)...${RESET}"
  cargo build --release --manifest-path "$ROOT/rust-cli/Cargo.toml"
  mkdir -p "$HOME/.local/bin"
  ln -sfn "$ROOT/rust-cli/target/release/ag-ig" "$HOME/.local/bin/ag-ig"
  RUST_LINKED=1
  echo "  ${GREEN}✓${RESET} linked $HOME/.local/bin/ag-ig"
fi

cat <<EOF

${BOLD}${GREEN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
  Installation Complete  ·  ${TOTAL_COUNT} skills linked to ${SKILLS_DIR}
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${RESET}

${BOLD}HOW TO USE${RESET}
  ${CYAN}1. Documentaries (docucast)${RESET}
     "Make a docucast documentary about how UPI works"
     ${DIM}Setup check:${RESET} zsh "$ROOT/docucast/scripts/setup.sh" check

  ${CYAN}2. Code-Animated Reels/Shorts (16 styles)${RESET}
     "/vox map explainer: why planes avoid Tibet"
     "/graph stat animation: 13.5% to 32.5% from 2024 to 2026"
     "/dan-koe minimal line art: one choice, then the next"
     ${DIM}Styles:${RESET} anthropic, breakdown, dan-koe, graph, kurzgesagt, low-poly,
             map-route, minecraft, minimalistic-graphics, ps2, roblox, sims,
             stick-figure, vox, zach-3d-films, zach-d-films

  ${CYAN}3. Instagram Growth & Writing (13 skills)${RESET}
     "/ig-reel write a Reel about AI agents in 2027"
     "/ig-caption lint my caption and check the 125-char cut"
     "/ig-human strip AI slop and score my draft"
     ${DIM}Optional voice profile:${RESET} copy "$ROOT/instagram-skills/templates/voice.md"
                             to "$IG_DIR/voice.md"

  ${CYAN}4. Fast Rust CLI (ag-ig)${RESET}
EOF

if [ "$RUST_LINKED" -eq 1 ]; then
  echo "     ${GREEN}✓ Installed at:${RESET} $HOME/.local/bin/ag-ig"
else
  echo "     ${YELLOW}Tip:${RESET} run 'bash install.sh --rust' to compile the 3.3 MB Rust binary"
fi

cat <<EOF
     ag-ig hookscore --hook "Stop using AI like a 2024 chatbot before 2027 starts."
     ag-ig beats script.txt --target 40
     ag-ig caption caption.txt --keywords "AI agents 2027,agentic AI,AI safety"
     ag-ig humanize draft.txt --report
     ag-ig detect draft.txt
     ag-ig swipe captured.tsv --out "$IG_DIR/swipe.md"

${BOLD}──────────────────────────────────────────────────────────────────────${RESET}
  ${BOLD}Packaged & Maintained by 8toy${RESET}
  ${CYAN}Telegram Channel:${RESET} https://t.me/PythonBotz
  ${CYAN}Owner / Contact :${RESET} https://t.me/TagCost
  ${CYAN}Repository      :${RESET} https://github.com/8toy/antigravity-skills
  ${DIM}Upstream MIT licenses preserved in LICENSES/ (docucast, Artem Novitckii, Jake Schincariol).${RESET}
${BOLD}──────────────────────────────────────────────────────────────────────${RESET}

EOF
