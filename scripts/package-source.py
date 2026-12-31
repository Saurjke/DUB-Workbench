from pathlib import Path
import argparse
import hashlib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
SKIP_DIRS = {"node_modules", "target", "__pycache__", ".git", "gen"}
SOURCE_DIRS = ("src", "src-tauri", "scripts", "checks", "dist", "docs")
REQUIRED = {
    "src/App.vue", "src/AudioSyncPane.vue", "src/AudioSyncBatch.vue", "src/AudioSyncResult.vue", "src/PreferenceSwitch.vue", "scripts/test-settings-switch.py", "src/audioSyncTypes.ts", "src/syncMatching.ts", "scripts/test-sync-batch.py", "src/HistoryPane.vue", "CHANGELOG.md", "src-tauri/src/audio_sync.rs",
    "src-tauri/Cargo.toml", "src-tauri/Cargo.lock", "src-tauri/tauri.conf.json",
    "package.json", "package-lock.json", "tsconfig.json", "vite.config.ts",
    "build-windows.cmd", "dist/index.html", "src-tauri/src/chapter_sync.rs", "src/SubtitleSyncPane.vue", "scripts/test-chapter-sync.py",
}

def files():
    for path in ROOT.iterdir():
        if path.is_file() and path.suffix not in {".log", ".zip", ".exe"}:
            yield path
    for directory in SOURCE_DIRS:
        for path in (ROOT / directory).rglob("*"):
            rel = path.relative_to(ROOT)
            if path.is_file() and not SKIP_DIRS.intersection(rel.parts) and path.suffix not in {".pyc", ".log"} and not (directory=="checks" and path.suffix==".csv"):
                yield path

def main():
    parser = argparse.ArgumentParser(description="Package the current source tree and prebuilt frontend.")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    paths = {path.relative_to(ROOT).as_posix(): path for path in files()}
    missing = REQUIRED - paths.keys()
    if missing:
        raise SystemExit(f"Required source files missing: {sorted(missing)}")
    output = args.output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for name, path in sorted(paths.items()):
            archive.write(path, "DUB-Workbench/" + name)
    # Check every archive member against the actual working source tree.
    with zipfile.ZipFile(output) as archive:
        expected = {"DUB-Workbench/" + name for name in paths}
        if set(archive.namelist()) != expected or archive.testzip() is not None:
            raise SystemExit("Archive inventory or CRC validation failed")
        for name, path in paths.items():
            if archive.read("DUB-Workbench/" + name) != path.read_bytes():
                raise SystemExit(f"Archive content mismatch: {name}")
    print(f"{output}: {len(paths)} files, {output.stat().st_size} bytes, SHA256 {hashlib.sha256(output.read_bytes()).hexdigest()}")

if __name__ == "__main__":
    main()