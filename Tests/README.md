# Tests and audits

- `test-*.py`, `test-*.mjs`, `test-*.ps1`: regression and integration checks.
- [audits/](audits/): historical audits and review reports.
- [core/](core/): standalone Rust core-check harness (historical).

Run from the repository root. Install frontend dependencies with `npm ci`, then build with `npm run build` before UI checks.

```powershell
node Tests/test-metadata-input.mjs
python Tests/test-operation-preview.py
cargo test --manifest-path src-tauri/Cargo.toml --locked --release --lib
```

Browser tests require Python Playwright and a Chromium executable (set `CHROMIUM_PATH` when needed). Some media tests require configured FFmpeg, MKVToolNix, or other external tools. Native Rust unit tests remain next to the code in `src-tauri/src` so Cargo can discover them.
