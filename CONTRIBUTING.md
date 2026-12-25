# Contributing

Thanks for helping improve **antigravity-skills**!

## Ways to Contribute

- **Bug reports & broken links:** Open an issue with your OS, tool versions (`bash`, `python3`, `rustc`/`cargo`, `node`), and exact command output.
- **Rust CLI (`rust-cli/`):** Improvements to `ag-ig` should preserve parity with the bundled Python 3 scripts in `instagram-skills/`. Run `cargo test --locked` before opening a PR.
- **Documentation & Showcase:** Real rendered outputs, tighter examples, or fixes to `README.md` are welcome.
- **Upstream Skills:** `docucast/`, `animation-skills/`, and `instagram-skills/` are vendored MIT-licensed upstream suites. For core changes to those tools, consider sending PRs upstream as well and keeping `LICENSES/` notices intact.

## Local Checks Before Opening a PR

```bash
# 1. Rust CLI tests
cargo test --locked --manifest-path rust-cli/Cargo.toml

# 2. Installer syntax & 30-symlink check
bash -n install.sh
TMP="$(mktemp -d)" && SKILLS_DIR="$TMP/skills" bash install.sh

# 3. Ensure README links & images resolve
python3 - <<'PY'
import pathlib, re, sys
root = pathlib.Path('.')
readme = (root / 'README.md').read_text()
missing = [t for t in sorted(set(re.findall(r'(?:src="|\]\()([^"#)]+)', readme)))
           if not t.startswith(('http://', 'https://')) and not (root / t).exists()]
assert not missing, f'Missing targets: {missing}'
print('OK')
PY
```

## Community

- Telegram Channel: [t.me/PythonBotz](https://t.me/PythonBotz)
- Maintainer: [t.me/TagCost](https://t.me/TagCost)
