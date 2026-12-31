//! Bounded session cache for MKVToolNix identification. A metadata stamp and
//! small content samples avoid re-reading entire multi-gigabyte media files.
use crate::mux::Info;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::SystemTime,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Stamp {
    path: PathBuf,
    size: u64,
    modified: SystemTime,
    created: Option<SystemTime>,
    sample: [u8; 32],
}
impl Stamp {
    fn read(path: &Path) -> std::io::Result<Self> {
        let path = path.canonicalize()?;
        let meta = fs::metadata(&path)?;
        if !meta.is_file() {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        let mut file = File::open(&path)?;
        let mut hash = Sha256::new();
        // Track headers are usually near the start; also inspect center and tail.
        // Timestamps and size detect ordinary edits outside these samples.
        const SAMPLE: u64 = 64 * 1024;
        const HEADER: u64 = 256 * 1024;
        for (start, len) in [(0, HEADER), (meta.len()/2, SAMPLE), (meta.len().saturating_sub(SAMPLE), SAMPLE)] {
            file.seek(SeekFrom::Start(start))?;
            let mut chunk = Vec::new();
            file.by_ref().take(len).read_to_end(&mut chunk)?;
            hash.update(chunk);
        }
        let after = fs::metadata(&path)?;
        if after.len() != meta.len() || after.modified()? != meta.modified()? {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        Ok(Self {path, size: meta.len(), modified: meta.modified()?, created: meta.created().ok(), sample: hash.finalize().into()})
    }
}
#[derive(Clone)]
struct Entry { media: Stamp, tool: Stamp, info: Info }
static CACHE: LazyLock<Mutex<HashMap<(PathBuf, PathBuf), Entry>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
pub(crate) fn invalidate(path:&Path){
    if let Ok(path)=path.canonicalize(){
        if let Ok(mut cache)=CACHE.lock(){cache.retain(|(media,_),_| media!=&path);}
    }
}
pub(crate) fn identify(path: &Path, tool: &Path, inspect: impl FnOnce() -> Result<Info,String>) -> Result<Info,String> {
    let (Ok(media), Ok(tool_stamp)) = (Stamp::read(path), Stamp::read(tool)) else { return inspect(); };
    let key = (media.path.clone(), tool_stamp.path.clone());
    if let Ok(cache) = CACHE.lock() {
        if let Some(entry) = cache.get(&key) {
            if entry.media == media && entry.tool == tool_stamp { return Ok(entry.info.clone()); }
        }
    }
    let info = inspect()?;
    // Never cache a result if the source changed while identification ran.
    if Stamp::read(path).ok().as_ref() != Some(&media) {
        return Err("Файл изменился во время чтения дорожек. Обновите список.".into());
    }
    if Stamp::read(tool).ok().as_ref() == Some(&tool_stamp) {
        if let Ok(mut cache) = CACHE.lock() {
            if cache.len() >= 512 { cache.clear(); }
            cache.insert(key, Entry {media, tool:tool_stamp, info:info.clone()});
        }
    }
    Ok(info)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn cached_identification_survives_refresh_and_invalidates_changed_media() {
        let dir = tempfile::tempdir().unwrap();
        let p=dir.path().join("video.mkv");let t=dir.path().join("mkvmerge.exe");
        fs::write(&p,b"first").unwrap();fs::write(&t,b"tool").unwrap();
        let calls=Cell::new(0);
        let run=||{calls.set(calls.get()+1);Ok(Info{tracks:vec![],attachments:vec![],details:serde_json::json!({})})};
        identify(&p,&t,run).unwrap();identify(&p,&t,run).unwrap();assert_eq!(calls.get(),1);
        fs::write(&p,b"other").unwrap();identify(&p,&t,run).unwrap();assert_eq!(calls.get(),2);
        fs::write(&t,b"new!").unwrap();identify(&p,&t,run).unwrap();assert_eq!(calls.get(),3);
    }
}
