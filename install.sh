#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SKILLS_DIR="${SKILLS_DIR:-$HOME/.claude/skills}"
IG_DIR="${IG_DIR:-$HOME/.claude/instagram}"

WITH_ANIM_SETUP=0
WITH_ANIM_VOICE=0
WITH_DOCUCAST_CHECK=0
WITH_RUST=0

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
  --animation-setup   Install animation-skills kit deps (three.js, Playwright Chromium, GSAP)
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

# 1. docucast (1 skill)
ln -sfn "$ROOT/docucast" "$SKILLS_DIR/docucast"
echo "linked /docucast"

# 2. animation-skills (16 styles; relative ../.. /kit paths stay intact via symlink)
for d in "$ROOT/animation-skills/skills"/*; do
  [ -d "$d" ] || continue
  name="$(basename "$d")"
  ln -sfn "$d" "$SKILLS_DIR/$name"
  echo "linked /$name"
done

# 3. instagram-skills (13 skills; sibling ../ig-reel paths stay intact)
for d in "$ROOT/instagram-skills/skills"/ig-*; do
  [ -d "$d" ] || continue
  name="$(basename "$d")"
  ln -sfn "$d" "$SKILLS_DIR/$name"
  echo "linked /$name"
done

if [ "$WITH_ANIM_SETUP" -eq 1 ]; then
  echo ""
  echo "==> Setting up animation-skills kit..."
  if [ "$WITH_ANIM_VOICE" -eq 1 ]; then
    bash "$ROOT/animation-skills/kit/setup.sh" --voice
  else
    bash "$ROOT/animation-skills/kit/setup.sh"
  fi
fi

if [ "$WITH_DOCUCAST_CHECK" -eq 1 ]; then
  echo ""
  echo "==> Checking docucast prerequisites..."
  zsh "$ROOT/docucast/scripts/setup.sh" check || true
fi

if [ "$WITH_RUST" -eq 1 ]; then
  echo ""
  echo "==> Building Rust CLI (ag-ig)..."
  cargo build --release --manifest-path "$ROOT/rust-cli/Cargo.toml"
  mkdir -p "$HOME/.local/bin"
  ln -sfn "$ROOT/rust-cli/target/release/ag-ig" "$HOME/.local/bin/ag-ig"
  echo "linked $HOME/.local/bin/ag-ig"
fi

echo ""
echo "Done. Linked 30 skills into $SKILLS_DIR"
echo "Optional: copy instagram-skills/templates/voice.md to $IG_DIR/voice.md"
