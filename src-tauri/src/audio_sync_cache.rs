//! Session-only, content-verified Audio Sync reports. Cache failures never block analysis.
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    sync::{Mutex, atomic::{AtomicBool, Ordering}},
    time::SystemTime,
};

#[derive(Debug, Clone, PartialEq, Eq)]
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
#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, PartialEq, Eq)]
struct Key {
    reference: Fingerprint,
    reference_stream: u32,
    target: Fingerprint,
    target_stream: u32,
    decoder: Stamp,
    guide_ms: i64,
    lengths: Option<(usize,usize)>,
}

/// Each method owns its own in-memory cache. Nothing is read from or written to disk.
pub(crate) struct SessionCache<T> {
    entries: Mutex<Vec<(Key, T)>>,
}
impl<T: Clone> SessionCache<T> {
    pub(crate) const fn new() -> Self {
        Self { entries: Mutex::new(Vec::new()) }
    }
    pub(crate) fn analyze(
        &self, ffmpeg: &str, reference: &str, reference_stream: u32,
        target: &str, target_stream: u32, cancel: &AtomicBool,
        progress: impl Fn(u8, &str), run: impl FnOnce() -> Result<T, String>,
    ) -> Result<(T, bool), String> {
        self.analyze_guided(ffmpeg,reference,reference_stream,target,target_stream,0,None,cancel,progress,run)
    }
    pub(crate) fn analyze_guided(
        &self, ffmpeg: &str, reference: &str, reference_stream: u32,
        target: &str, target_stream: u32, guide_ms: i64, lengths: Option<(usize,usize)>, cancel: &AtomicBool,
        progress: impl Fn(u8,&str), run: impl FnOnce()->Result<T,String>,
    ) -> Result<(T,bool),String> {
        interrupted(cancel)?;
        let prepare = || -> Option<Key> {
            let decoder = Stamp::read(Path::new(ffmpeg)).ok()?;
            progress(1, "Проверка файлов для кэша");
            Some(Key { reference: fingerprint(Path::new(reference), cancel).ok()?, reference_stream,
                target: fingerprint(Path::new(target), cancel).ok()?, target_stream, decoder, guide_ms, lengths })
        };
        let key = prepare();
        interrupted(cancel)?;
        let Some(key) = key else { return run().map(|r| (r, false)); };
        let unchanged = || {
            Stamp::read(Path::new(reference)).ok().as_ref() == Some(&key.reference.stamp)
                && Stamp::read(Path::new(target)).ok().as_ref() == Some(&key.target.stamp)
                && Stamp::read(Path::new(ffmpeg)).ok().as_ref() == Some(&key.decoder)
        };
        if let Ok(entries) = self.entries.lock() {
            if let Some((_, report)) = entries.iter().find(|(k, _)| k == &key) {
                if unchanged() {
                    interrupted(cancel)?;
                    progress(100, "Результат из кэша");
                    return Ok((report.clone(), true));
                }
            }
        }
        let report = run()?;
        interrupted(cancel)?;
        if !unchanged() {
            return Err("Файлы изменились во время анализа. Запустите анализ повторно.".into());
        }
        if let Ok(mut entries) = self.entries.lock() {
            entries.retain(|(k, _)| k != &key);
            if entries.len() >= 256 { entries.remove(0); }
            entries.push((key, report.clone()));
        }
        Ok((report, false))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell,fs};
    #[test]
    fn cache_dies_with_session_and_checks_content_and_streams() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.flac");
        let b = dir.path().join("b.flac");
        let tool = dir.path().join("ffmpeg.exe");
        for (p, bytes) in [(&a, b"aaaa"), (&b, b"bbbb"), (&tool, b"tool")] { fs::write(p, bytes).unwrap(); }
        let standard = SessionCache::new();
        let spectral = SessionCache::new();
        let cancel = AtomicBool::new(false);
        let calls = Cell::new(0);
        let run = |cache: &SessionCache<u32>, stream| cache.analyze(tool.to_str().unwrap(), a.to_str().unwrap(), 0, b.to_str().unwrap(), stream, &cancel, |_,_| {}, || {
            calls.set(calls.get() + 1); Ok(calls.get())
        }).unwrap();
        assert_eq!(run(&standard,0), (1,false));
        assert_eq!(run(&standard,0), (1,true));
        assert_eq!(run(&spectral,0), (2,false));
        assert_eq!(run(&SessionCache::new(),0), (3,false));
        let modified = fs::metadata(&b).unwrap().modified().unwrap();
        fs::write(&b, b"cccc").unwrap();
        File::options().write(true).open(&b).unwrap().set_modified(modified).unwrap();
        assert_eq!(run(&standard,0), (4,false));
        assert_eq!(run(&standard,0), (4,true));
        assert_eq!(run(&standard,1), (5,false));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(),3);
        cancel.store(true, Ordering::Relaxed);
        assert!(standard.analyze(tool.to_str().unwrap(),a.to_str().unwrap(),0,b.to_str().unwrap(),0,&cancel,|_,_|{},||panic!("cancelled")).is_err());
    }
}
