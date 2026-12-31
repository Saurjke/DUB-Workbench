//! Persistent, content-verified Audio Sync reports. Cache failures never block analysis.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::SystemTime,
};

const CACHE_SCHEMA: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Stamp {
    path: PathBuf,
    size: u64,
    modified: SystemTime,
}
impl Stamp {
    fn read(path: &Path) -> io::Result<Self> {
        let path = path.canonicalize()?;
        let meta = fs::metadata(&path)?;
        if !meta.is_file() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Not a file"));
        }
        Ok(Self { path, size: meta.len(), modified: meta.modified()? })
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Fingerprint {
    stamp: Stamp,
    sha256: String,
}
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes { let _ = write!(out, "{b:02x}"); }
    out
}
fn interrupted(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) { Err("Отменено".into()) } else { Ok(()) }
}
fn fingerprint(path: &Path, cancel: &AtomicBool) -> io::Result<Fingerprint> {
    let stamp = Stamp::read(path)?;
    let mut file = File::open(&stamp.path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 1024 * 1024];
    loop {
        if cancel.load(Ordering::Relaxed) { return Err(io::ErrorKind::Interrupted.into()); }
        let n = file.read(&mut buffer)?;
        if n == 0 { break; }
        hasher.update(&buffer[..n]);
    }
    if Stamp::read(path)? != stamp {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "File changed during verification"));
    }
    Ok(Fingerprint { stamp, sha256: hex(&hasher.finalize()) })
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Key {
    schema: u32,
    algorithm: String,
    reference: PathBuf,
    reference_stream: u32,
    target: PathBuf,
    target_stream: u32,
    decoder: Stamp,
}
#[derive(Debug, Serialize, Deserialize)]
struct Stored<T> {
    key: Key,
    reference: Fingerprint,
    target: Fingerprint,
    report: T,
}
fn algorithm_id() -> String {
    // Invalidate reports if decoding or analysis code changes, but not on unrelated UI updates.
    let mut hash = Sha256::new();
    hash.update(include_bytes!("audio_sync.rs"));
    hash.update(include_bytes!("engine.rs"));
    hex(&hash.finalize())
}
fn key_file(dir: &Path, key: &Key) -> Option<PathBuf> {
    let encoded = serde_json::to_vec(key).ok()?;
    Some(dir.join(format!("{}.json", hex(&Sha256::digest(encoded)))))
}
fn save<T: Serialize>(path: &Path, value: &Stored<T>) -> Result<(), Box<dyn std::error::Error>> {
    let parent = path.parent().ok_or("Missing cache directory")?;
    fs::create_dir_all(parent)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer(&mut temp, value)?;
    temp.flush()?;
    temp.persist(path)?;
    Ok(())
}

/// Returns (report, cache hit). Both input roles and absolute stream indices are significant.
pub(crate) fn analyze<T: Serialize + DeserializeOwned>(
    dir: Option<&Path>, ffmpeg: &str, reference: &str, reference_stream: u32,
    target: &str, target_stream: u32, cancel: &AtomicBool,
    progress: impl Fn(u8, &str), run: impl FnOnce() -> Result<T, String>,
) -> Result<(T, bool), String> {
    interrupted(cancel)?;
    let Some(dir) = dir else { return run().map(|r| (r, false)); };
    let prepare = || -> Option<(Key, Fingerprint, Fingerprint, PathBuf)> {
        let decoder = Stamp::read(Path::new(ffmpeg)).ok()?;
        progress(1, "Проверка файлов для кэша");
        let a = fingerprint(Path::new(reference), cancel).ok()?;
        let b = fingerprint(Path::new(target), cancel).ok()?;
        let key = Key {
            schema: CACHE_SCHEMA, algorithm: algorithm_id(),
            reference: a.stamp.path.clone(), reference_stream,
            target: b.stamp.path.clone(), target_stream, decoder,
        };
        let path = key_file(dir, &key)?;
        Some((key, a, b, path))
    };
    let data = prepare();
    interrupted(cancel)?;
    let Some((key, a, b, path)) = data else { return run().map(|r| (r, false)); };
    let unchanged = || {
        Stamp::read(Path::new(reference)).ok().as_ref() == Some(&a.stamp)
            && Stamp::read(Path::new(target)).ok().as_ref() == Some(&b.stamp)
            && Stamp::read(Path::new(ffmpeg)).ok().as_ref() == Some(&key.decoder)
    };
    // Size limit protects against accidental or corrupt oversized cache entries.
    if fs::metadata(&path).is_ok_and(|m| m.len() <= 4 * 1024 * 1024) {
        if let Ok(bytes) = fs::read(&path) {
            if let Ok(stored) = serde_json::from_slice::<Stored<T>>(&bytes) {
                if stored.key == key && stored.reference == a && stored.target == b && unchanged() {
                    interrupted(cancel)?;
                    progress(100, "Результат из кэша");
                    return Ok((stored.report, true));
                }
            }
        }
    }
    interrupted(cancel)?;
    let report = run()?;
    interrupted(cancel)?;
    if !unchanged() {
        return Err("Файлы изменились во время анализа. Запустите анализ повторно.".into());
    }
    // Serialize by reference; keep the original report available even if storage fails.
    let entry = Stored { key, reference: a, target: b, report: &report };
    let _ = save(&path, &entry);
    Ok((report, false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn persistent_cache_detects_changed_content_and_streams() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.flac");
        let b = dir.path().join("b.flac");
        let tool = dir.path().join("ffmpeg.exe");
        for (p, bytes) in [(&a, b"aaaa"), (&b, b"bbbb"), (&tool, b"tool")] { fs::write(p, bytes).unwrap(); }
        let cache = dir.path().join("cache");
        let cancel = AtomicBool::new(false);
        let calls = Cell::new(0);
        let run = |stream| analyze(Some(&cache), tool.to_str().unwrap(), a.to_str().unwrap(), 0, b.to_str().unwrap(), stream, &cancel, |_,_| {}, || {
            calls.set(calls.get() + 1); Ok(calls.get())
        }).unwrap();
        assert_eq!(run(0), (1, false));
        assert_eq!(run(0), (1, true));
        // Change contents while retaining both original size and modification time.
        let modified = fs::metadata(&b).unwrap().modified().unwrap();
        fs::write(&b, b"cccc").unwrap();
        File::options().write(true).open(&b).unwrap().set_modified(modified).unwrap();
        assert_eq!(run(0), (2, false));
        assert_eq!(run(0), (2, true));
        assert_eq!(run(1), (3, false));
        fs::write(&a, b"aaaaa").unwrap();
        assert_eq!(run(0), (4, false));
        // Corruption is a miss, never an analysis error.
        for f in fs::read_dir(&cache).unwrap() { fs::write(f.unwrap().path(), b"broken").unwrap(); }
        assert_eq!(run(0), (5, false));
        assert_eq!(run(0), (5, true));
        cancel.store(true, Ordering::Relaxed);
        assert!(analyze::<u32>(Some(&cache),tool.to_str().unwrap(),a.to_str().unwrap(),0,b.to_str().unwrap(),0,&cancel,|_,_|{},||panic!("cancelled")).is_err());
    }
}
