use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::LazyLock,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Tools {
    pub(crate) eac3to: String,
    pub(crate) ffmpeg: String,
    pub(crate) qaac: String,
    pub(crate) mkvmerge: String,
    pub(crate) mkvpropedit: String,
}
impl Default for Tools {
    fn default() -> Self {
        Self {
            eac3to: r"C:\Media Tools\eac3to\eac3to.exe".into(),
            ffmpeg: r"C:\Media Tools\ffmpeg\bin\ffmpeg.exe".into(),
            qaac: r"C:\Media Tools\Qaac\qaac64.exe".into(),
            mkvmerge: r"C:\Media Tools\mkvtoolnix\mkvmerge.exe".into(),
            mkvpropedit: r"C:\Media Tools\mkvtoolnix\mkvpropedit.exe".into(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    pub(crate) tools: Tools,
    pub(crate) qaac_quality: u8,
    pub(crate) keep_dialnorm: bool,
    pub(crate) qaac_encoder_quality: u8,
    pub(crate) mp3_quality: u8,
    pub(crate) vorbis_quality: u8,
    pub(crate) eac3to_normalize: bool,
    pub(crate) eac3to_true_peak: Option<i8>,
    pub(crate) eac3to_loudness: bool,
    pub(crate) eac3to_allow_drc: bool,
    pub(crate) eac3to_apply_dialnorm: bool,
    pub(crate) ffmpeg_bitrate: u32,
    pub(crate) ffmpeg_aac_quality: u8,
}
impl Settings {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.qaac_quality > 127 || self.qaac_encoder_quality > 2 || self.mp3_quality > 9 || self.vorbis_quality > 10 || ![32,40,48,56,64,80,96,112,128,160,192,224,256,320,384,448,512,576,640].contains(&self.ffmpeg_bitrate) || !(1..=5).contains(&self.ffmpeg_aac_quality) {
            return Err("Проверьте глобальные настройки качества аудио".into());
        }
        if self.eac3to_true_peak.is_some_and(|v| !(-12..=-1).contains(&v)) {
            return Err("Цель True Peak должна быть от -12 до -1 dBTP".into());
        }
        Ok(())
    }
    pub(crate) fn tool_availability(&self) -> [bool; 5] {
        [
            &self.tools.eac3to,
            &self.tools.ffmpeg,
            &self.tools.qaac,
            &self.tools.mkvmerge,
            &self.tools.mkvpropedit,
        ]
        .map(|s| Path::new(s).is_file())
    }
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            tools: Tools::default(),
            qaac_quality: 91,
            keep_dialnorm: true,
            qaac_encoder_quality: 2,
            mp3_quality: 0,
            vorbis_quality: 8,
            eac3to_normalize: false,
            eac3to_true_peak: None,
            eac3to_loudness: false,
            eac3to_allow_drc: false,
            eac3to_apply_dialnorm: false,
            ffmpeg_bitrate: 256,
            ffmpeg_aac_quality: 2,
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Engine {
    Eac3to,
    Ffmpeg,
    RawAac,
    RawMp3,
    Qaac,
    Copy,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Task {
    pub(crate) input: PathBuf,
    pub(crate) output: PathBuf,
    pub(crate) folder: String,
    pub(crate) name: String,
    pub(crate) delay: i64,
    pub(crate) engine: Engine,
    pub(crate) warning: Option<String>,
}
#[derive(Debug, Serialize)]
pub(crate) struct Scan {
    pub(crate) root: PathBuf,
    pub(crate) tasks: Vec<Task>,
    pub(crate) warnings: Vec<String>,
}

/// Largest supported delay in milliseconds (one hour).
pub(crate) const MAX_DELAY_MS: i64 = 3_600_000;

pub(crate) fn parse_delay(name: &str) -> Option<i64> {
    static DELAY: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^([+-]?\d+)(?:ms)?(?:$|[\s_])").expect("valid delay regex")
    });
    let value: i64 = DELAY.captures(name.trim())?.get(1)?.as_str().parse().ok()?;
    if (-MAX_DELAY_MS..=MAX_DELAY_MS).contains(&value) {
        Some(value)
    } else {
        None
    }
}
pub(crate) fn engine_for(ext: &str, delay: i64) -> Option<Engine> {
    let engine = match ext.to_ascii_lowercase().as_str() {
        "wav" | "w64" | "flac" | "ac3" | "eac3" | "dts" => Engine::Eac3to,
        "m4a" => Engine::Qaac,
        "mp3" | "ogg" | "opus" | "aac" | "mka" => Engine::Ffmpeg,
        _ => return None,
    };
    Some(if delay == 0 { Engine::Copy } else { engine })
}
#[cfg(test)]
pub(crate) fn scan(root: &Path) -> Result<Scan, String> { scan_with_mode(root, "auto") }
pub(crate) fn scan_with_mode(root: &Path, mode: &str) -> Result<Scan, String> {
    if !["auto", "qaac", "ac3", "packet", "native", "lossless", "recode"].contains(&mode) { return Err("Неизвестный режим задержки".into()); }
    if !root.is_absolute() || !root.is_dir() {
        return Err("Укажите абсолютный путь к существующей папке".into());
    }
    let mut result = Scan {
        root: root.to_path_buf(),
        tasks: vec![],
        warnings: vec![],
    };
    for entry in fs::read_dir(root).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.file_type().map_err(|e| e.to_string())?.is_dir() {
            continue;
        }
        let folder = entry.file_name().to_string_lossy().into_owned();
        if folder.starts_with(".dub-") {
            continue;
        }
        let Some(delay) = parse_delay(&folder) else {
            result
                .warnings
                .push(format!("Пропущена папка без корректной задержки: {folder}"));
            continue;
        };
        for file in fs::read_dir(entry.path()).map_err(|e| e.to_string())? {
            let file = file.map_err(|e| e.to_string())?;
            if !file.file_type().map_err(|e| e.to_string())?.is_file() {
                continue;
            }
            let path = file.path();
            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
            let Some(mut engine) = engine_for(ext, delay) else {
                continue;
            };
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            // Only direct files in delay folders are inputs. A filename suffix
            // is not evidence that a source has already been processed.
            if stem.is_empty() {
                continue;
            }
            let mut output_ext = ext;
            let mut warning = None;
            if delay != 0 {
                let native = engine == Engine::Eac3to;
                let raw = match ext.to_ascii_lowercase().as_str() {
                    "aac" => Some(Engine::RawAac),
                    "mp3" => Some(Engine::RawMp3),
                    _ => None,
                };
                match mode {
                    "native" if native => {},
                    "packet" | "lossless" if raw.is_some() => engine = raw.unwrap(),
                    "lossless" if native => {},
                    "native" | "packet" | "lossless" => warning = Some("Формат не поддерживается выбранным режимом; перекодирование отключено".into()),
                    "qaac" => { engine = Engine::Qaac; output_ext = "m4a"; },
                    "ac3" => { engine = Engine::Ffmpeg; output_ext = "ac3"; },
                    "recode" if native => warning = Some("Выберите QAAC, AC3 или режим eac3to для этого формата".into()),
                    _ => {}
                }
            }
            let output = root.join(format!("{stem}-new.{output_ext}"));
            if output.exists() { warning = Some("Результат уже существует".into()); }
            result.tasks.push(Task {
                input: path,
                output,
                folder: folder.clone(),
                name: file.file_name().to_string_lossy().into_owned(),
                delay,
                engine,
                warning,
            });
        }
    }
    let mut counts = HashMap::new();
    for task in &result.tasks {
        *counts
            .entry(task.output.to_string_lossy().to_lowercase())
            .or_insert(0) += 1;
    }
    for task in &mut result.tasks {
        if counts
            .get(&task.output.to_string_lossy().to_lowercase())
            .is_some_and(|count| *count > 1)
        {
            task.warning = Some("Конфликт: одинаковое имя результата".into());
        }
    }
    result.tasks.sort_by(|a, b| a.input.cmp(&b.input));
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_wire_contract_and_tool_order() {
        let d = tempfile::tempdir().unwrap();
        let tool = d.path().join("custom ! +.exe");
        fs::write(&tool, b"fixture").unwrap();
        let missing = d.path().join("missing.exe");
        let json = serde_json::json!({"tools": {"eac3to": missing, "ffmpeg": tool, "qaac": missing, "mkvmerge": missing, "mkvpropedit": tool}, "qaac_quality":91, "keep_dialnorm":true});
        let settings: Settings = serde_json::from_value(json).unwrap();
        assert_eq!(
            settings.tool_availability(),
            [false, true, false, false, true]
        );
        let serialized = serde_json::to_value(settings).unwrap();
        assert_eq!(serialized["qaac_quality"], 91);
        assert_eq!(serialized["keep_dialnorm"], true);
        assert_eq!(serialized["tools"]["ffmpeg"], tool.to_str().unwrap());
        assert_eq!(serde_json::to_value(Engine::Qaac).unwrap(), "qaac");
    }

    #[test]
    fn delays() {
        for (name, expected) in [
            ("+120 фильм", Some(120)),
            ("-157ms", Some(-157)),
            ("0", Some(0)),
            ("+1200_Release", Some(1200)),
            ("abc", None),
            ("123abc", None),
            ("+999999999", None),
        ] {
            assert_eq!(parse_delay(name), expected);
        }
    }
    #[test]
    fn engines() {
        assert_eq!(engine_for("M4A", 100), Some(Engine::Qaac));
        assert_eq!(engine_for("mp3", -100), Some(Engine::Ffmpeg));
        assert_eq!(engine_for("AAC", -550), Some(Engine::Ffmpeg));
        assert_eq!(engine_for("mka", 550), Some(Engine::Ffmpeg));
        assert_eq!(engine_for("AC3", 0), Some(Engine::Copy));
        assert_eq!(engine_for("thd", 20), None);
    }
    #[test]
    fn batch_formats_and_modes(){
        let d=tempfile::tempdir().unwrap();
        let p=d.path().join("-550");fs::create_dir(&p).unwrap();
        for f in ["aac","mka","ogg","flac","mp3"]{fs::write(p.join(format!("episode-{f}.{f}")),b"x").unwrap();}
        let a=scan_with_mode(d.path(),"auto").unwrap();assert_eq!(a.tasks.len(),5);
        let b=scan_with_mode(d.path(),"qaac").unwrap();assert_eq!(b.tasks.iter().filter(|t|t.engine==Engine::Qaac).count(),5);
        let c=scan_with_mode(d.path(),"ac3").unwrap();assert_eq!(c.tasks.iter().filter(|t|t.output.extension().unwrap()=="ac3").count(),5);
        let e=scan_with_mode(d.path(),"packet").unwrap();assert_eq!(e.tasks.iter().filter(|t|t.engine==Engine::RawAac).count(),1);
        assert_eq!(e.tasks.iter().filter(|t|t.engine==Engine::RawMp3).count(),1);
        assert_eq!(e.tasks.iter().filter(|t|t.warning.is_none()).count(),2);
        let l=scan_with_mode(d.path(),"lossless").unwrap();
        assert_eq!(l.tasks.iter().filter(|t|t.warning.is_none()).count(),3);
        let n=scan_with_mode(d.path(),"native").unwrap();
        assert_eq!(n.tasks.iter().filter(|t|t.warning.is_none()).count(),1);
    }
    #[test]
    fn conflicts_and_non_delay_folders() {
        let root = tempfile::tempdir().unwrap();
        for folder in ["+120", "-200", "invalid"] {
            fs::create_dir(root.path().join(folder)).unwrap();
            fs::write(root.path().join(folder).join("track!.ac3"), b"test").unwrap();
        }
        fs::write(root.path().join("+120").join("old-new.ac3"), b"x").unwrap();
        let scan = scan(root.path()).unwrap();
        assert_eq!(scan.tasks.len(), 3);
        assert_eq!(scan.tasks.iter().filter(|t|t.name=="track!.ac3"&&t.warning.is_some()).count(),2);
        let source = scan.tasks.iter().find(|t|t.name=="old-new.ac3").unwrap();
        assert!(source.warning.is_none());
        assert_eq!(source.output,root.path().join("old-new-new.ac3"));
        assert_eq!(scan.warnings.len(), 1);
    }
    #[test]
    fn suffixed_inputs_and_existing_root_results() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("+6");
        fs::create_dir(&folder).unwrap();
        for name in ["show.ac3","other-new.ac3","third-NEW.ac3","fourth-new-new.ac3"] {
            fs::write(folder.join(name),b"source").unwrap();
        }
        // Ready files in the parent directory are not inputs.
        fs::write(root.path().join("other-new-new.ac3"),b"existing result").unwrap();
        fs::write(root.path().join("unrelated-new.ac3"),b"unrelated").unwrap();
        let plan=scan_with_mode(root.path(),"lossless").unwrap();
        assert_eq!(plan.tasks.len(),4);
        for (name,output) in [("show.ac3","show-new.ac3"),("other-new.ac3","other-new-new.ac3"),("third-NEW.ac3","third-NEW-new.ac3"),("fourth-new-new.ac3","fourth-new-new-new.ac3")] {
            let t=plan.tasks.iter().find(|t|t.name==name).unwrap();
            assert_eq!(t.delay,6);
            assert_eq!(t.input,folder.join(name));
            assert_eq!(t.output,root.path().join(output));
            assert_eq!(t.warning.is_some(),name=="other-new.ac3");
        }
        assert_eq!(fs::read(root.path().join("other-new-new.ac3")).unwrap(),b"existing result");
        fs::write(folder.join("newly-added-new.ac3"),b"source").unwrap();
        assert_eq!(scan_with_mode(root.path(),"lossless").unwrap().tasks.len(),5);
    }
}

#[cfg(test)]
impl Settings {
    pub(crate) fn for_tool_tests() -> Self {
        let mut settings = Self::default();
        for (variable, path) in [
            ("DUB_TEST_FFMPEG", &mut settings.tools.ffmpeg),
            ("DUB_TEST_QAAC", &mut settings.tools.qaac),
            ("DUB_TEST_MKVMERGE", &mut settings.tools.mkvmerge),
            ("DUB_TEST_MKVPROPEDIT", &mut settings.tools.mkvpropedit),
            ("DUB_TEST_EAC3TO", &mut settings.tools.eac3to),
        ] {
            if let Ok(value) = std::env::var(variable) {
                *path = value;
            }
        }
        settings
    }
}
