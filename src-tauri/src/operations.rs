use crate::{
    engine::{self, Log},
    model::{self, Settings, Task},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        atomic::{AtomicBool, Ordering},
        LazyLock,
    },
};

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub(crate) struct Request {
    kind: String,
    root: String,
    recursive: bool,
    format: String,
    bitrate: u32,
    quality: u32,
    ffmpeg_mode: String,
    ffmpeg_quality: u32,
    custom_codec: String,
    custom_args: String,
    mode: String,
    from_fps: String,
    to_fps: String,
    delay: i64,
    timestamp: String,
    text: String,
    order: String,
    defaults: String,
    languages: String,
    dimensions: String,
    audio_folder: String,
    audio_ext: String,
    language: String,
    video_language: String,
    preset: String,
    cq: u32,
    gpu_decode: String,
    keep_other: bool,
}
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Row {
    pub(crate) input: PathBuf,
    pub(crate) output: PathBuf,
    pub(crate) name: String,
    engine: String,
    pub(crate) warning: Option<String>,
}
const AUDIO: &[&str] = &[
    "wav", "w64", "flac", "ac3", "eac3", "dts", "aac", "m4a", "mp3", "ogg", "opus", "thd",
    "truehd", "dtshd", "mka",
];
const EAC: &[&str] = &[
    "wav", "w64", "flac", "ac3", "eac3", "dts", "aac", "thd", "truehd", "dtshd",
];
const VIDEO: &[&str] = &[
    "mkv", "mp4", "m4v", "mov", "ts", "m2ts", "avi", "webm", "mpg", "mpeg", "wmv", "vob",
];
const MATROSKA: &[&str] = &["mkv", "mka", "mks", "mk3d"];
fn ext(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
fn stem(p: &Path) -> String {
    p.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn files(root: &Path, recursive: bool, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(root).map_err(|e| e.to_string())? {
        let e = entry.map_err(|e| e.to_string())?;
        let t = e.file_type().map_err(|e| e.to_string())?;
        let n = e.file_name().to_string_lossy().to_lowercase();
        if t.is_file() {
            out.push(e.path());
        } else if recursive
            && t.is_dir()
            && !n.starts_with(".dub-")
            && !["completed", "qaac", "dub-results"].contains(&n.as_str())
        {
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if e.metadata().map_err(|e| e.to_string())?.file_attributes() & 0x400 != 0 {
                    continue;
                }
            }
            files(&e.path(), true, out)?;
        }
    }
    Ok(())
}
fn auto_fps_format(extension: &str) -> &str {
    match extension {
        "wav" | "w64" | "ac3" | "dts" | "flac" => extension,
        _ => "flac",
    }
}
fn checked_fps(s: &str) -> Result<String, String> {
    let v: f64 = s
        .replace(',', ".")
        .parse()
        .map_err(|_| "Некорректный FPS")?;
    if !(1.0..=120.0).contains(&v) {
        return Err("FPS: 1–120".into());
    }
    Ok(format!("{v:.3}"))
}
fn pairs(s: &str) -> Result<Vec<(String, String)>, String> {
    s.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (a, b) = l
                .split_once('=')
                .ok_or("Ожидается номер=значение, по одному на строку")?;
            if a.trim().parse::<u32>().is_err() || b.trim().is_empty() {
                return Err("Некорректный номер или значение".into());
            }
            Ok((a.trim().into(), b.trim().into()))
        })
        .collect()
}
fn validate_ffmpeg_audio(r: &Request) -> Result<(), String> {
    match r.ffmpeg_mode.as_str() {
        "" | "cbr" => {
            if r.format == "aac" && !(32..=1024).contains(&r.bitrate) {
                return Err("AAC: 32–1024 кбит/с".into());
            }
            if r.format == "ac3" && ![32,40,48,56,64,80,96,112,128,160,192,224,256,320,384,448,512,576,640].contains(&r.bitrate) {
                return Err("AC3: выберите допустимый битрейт".into());
            }
        }
        "vbr" if r.format == "aac" && (1..=5).contains(&r.ffmpeg_quality) => {}
        "smart" | "smart_hq" => {}
        _ => return Err("Недопустимый режим FFmpeg или качество AAC (1–5)".into()),
    }
    Ok(())
}
fn smart_audio_bitrate(format: &str, hq: bool, channels: u32) -> Result<u32, String> {
    match (format, hq, channels) {
        ("aac", false, 1..=2) => Ok(128),
        ("aac", true, 1..=2) => Ok(192),
        ("aac", false, 3..=6) => Ok(256),
        ("aac", true, 3..=6) => Ok(384),
        ("aac", false, 7..=8) => Ok(384),
        ("aac", true, 7..=8) => Ok(512),
        ("ac3", false, 1..=2) => Ok(192),
        ("ac3", true, 1..=2) => Ok(256),
        ("ac3", false, 3..=6) => Ok(448),
        ("ac3", true, 3..=6) => Ok(640),
        _ => Err("Число каналов не поддерживается выбранным профилем; автоматическое сведение отключено".into()),
    }
}
fn audio_channels(settings: &Settings, cwd: &Path, input: &Path) -> Result<u32, String> {
    let probe = Path::new(&settings.tools.ffmpeg).with_file_name(if cfg!(windows) { "ffprobe.exe" } else { "ffprobe" });
    let output = engine::cmd(&probe.to_string_lossy(), cwd)?
        .args(["-v","error","-select_streams","a:0","-show_entries","stream=channels","-of","csv=p=0"])
        .arg(input).output().map_err(|e| e.to_string())?;
    if !output.status.success() { return Err(format!("FFprobe: {}", String::from_utf8_lossy(&output.stderr))); }
    String::from_utf8_lossy(&output.stdout).trim().parse().map_err(|_| "FFprobe: не определено число каналов".into())
}
fn is_hevc(r: &Request) -> bool {
    r.preset.starts_with("hevc") || (r.preset == "custom" && ["hevc_nvenc", "hevc_vulkan", "libx265"].contains(&r.custom_codec.as_str()))
}
// Only encoder options are accepted. No input/output, mapping or shell arguments.
fn custom_video_args(r: &Request) -> Result<Vec<&str>, String> {
    if !["h264_nvenc", "hevc_nvenc", "libx264", "libx265", "h264_vulkan", "hevc_vulkan", "av1_vulkan"].contains(&r.custom_codec.as_str()) {
        return Err("Выберите поддерживаемый видеокодек".into());
    }
    let args: Vec<&str> = r.custom_args.split_whitespace().collect();
    if args.is_empty() || args.len() > 160 || args.len() % 2 != 0 {
        return Err("Параметры должны состоять из пар: -ключ значение".into());
    }
    const ALLOWED: &[&str] = &["preset","tune","rc","cq","crf","b:v","multipass","rc-lookahead","g","bf","b_ref_mode","spatial-aq","aq-strength","temporal-aq","profile:v","pix_fmt","tier","level","nonref_p","no-scenecut","qmin","qmax","bufsize","maxrate","minrate","gpu","surfaces","strict_gop","zerolatency","weighted_pred","b_adapt","forced-idr"];
    for pair in args.chunks_exact(2) {
        let key = pair[0].strip_prefix('-').unwrap_or("");
        let key = key.strip_suffix(":v:0").unwrap_or(key);
        if !(ALLOWED.contains(&key) || pair[0].strip_prefix('-').and_then(|k| k.strip_suffix(":0")).is_some_and(|k| ALLOWED.contains(&k))) || !pair[1].bytes().all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b)) || pair[1].starts_with('-') && pair[1][1..].parse::<f64>().is_err() {
            return Err(format!("Недопустимый параметр: {} {}", pair[0], pair[1]));
        }
    }
    Ok(args)
}
fn validate(r: &Request) -> Result<(), String> {
    static TIMESTAMP: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"^\d{1,3}:[0-5]\d:[0-5]\d(\.\d{3})?$").expect("valid timestamp regex")
    });
    match r.kind.as_str() {
        "manual_delay" | "edit" => {
            if !(-model::MAX_DELAY_MS..=model::MAX_DELAY_MS).contains(&r.delay) {
                return Err("Задержка: ±3600000 мс".into());
            }
            if r.kind == "edit" && !TIMESTAMP.is_match(&r.timestamp) {
                return Err("Время: H:MM:SS.mmm".into());
            }
        }
        "fps" => {
            if checked_fps(&r.from_fps)? == checked_fps(&r.to_fps)? {
                return Err("Исходный и целевой FPS совпадают".into());
            }
            if !["auto", "flac", "wav", "ac3", "eac3", "dts", "aac"].contains(&r.format.as_str()) {
                return Err("Выберите выходной аудиоформат".into());
            }
        }
        "convert" => {
            if !["mkv", "mka", "mp4", "qaac", "aac", "ac3"].contains(&r.format.as_str()) {
                return Err("Выберите формат".into());
            }
            if ["aac", "ac3"].contains(&r.format.as_str()) {
                validate_ffmpeg_audio(r)?;
            }
            if r.format == "qaac"
                && (r.quality > 127
                    || !(32..=768).contains(&r.bitrate)
                    || !["tvbr", "cvbr", "smart", "smart_hq"].contains(&r.mode.as_str()))
            {
                return Err("Некорректные настройки QAAC".into());
            }
        }
        "encode" => {
            if r.preset == "custom" {
                custom_video_args(r)?;
                if r.custom_codec.ends_with("_vulkan") && !["", "none"].contains(&r.gpu_decode.as_str()) { return Err("Для кодирования Vulkan выберите GPU Decode: none (CPU). Кадры загружаются в Vulkan автоматически.".into()); }
            } else if !["h264_max", "h264_balanced", "hevc_main10", "hevc_balanced"]
                .contains(&r.preset.as_str())
                || !(1..=51).contains(&r.cq)
            {
                return Err("CQ: 1–51; выберите пресет".into());
            }
            if !["", "mkv", "mp4"].contains(&r.format.as_str())
                || !["", "none", "auto", "cuda", "vaapi", "dxva2", "qsv", "d3d11va", "opencl", "vulkan", "d3d12va"]
                    .contains(&r.gpu_decode.as_str())
            {
                return Err("Недопустимый формат результата или GPU Decode".into());
            }
        }
        "rename" => {
            let p = pairs(&r.text)?;
            if p.is_empty() || p.iter().any(|(a, _)| a == "0") {
                return Err("Введите номера аудиодорожек начиная с 1".into());
            }
        }
        "flags" => {
            let p = pairs(&r.defaults)?;
            if p.is_empty()
                || p.iter()
                    .any(|(a, b)| a == "0" || !["0", "1"].contains(&b.as_str()))
            {
                return Err("Номер дорожки с 1 = 0 или 1".into());
            }
        }
        "tracks" => {
            for s in [&r.text, &r.defaults, &r.languages, &r.dimensions] {
                pairs(s)?;
            }
            if pairs(&r.defaults)?
                .iter()
                .any(|(_, b)| !["0", "1"].contains(&b.as_str()))
            {
                return Err("Флаг default: 0 или 1".into());
            }
            if !r.order.trim().is_empty() {
                let mut seen = HashSet::new();
                for x in r.order.split(',') {
                    let i = x
                        .trim()
                        .parse::<u32>()
                        .map_err(|_| "Порядок: ID через запятую")?;
                    if !seen.insert(i) {
                        return Err("Повтор ID в порядке".into());
                    }
                }
            }
        }
        "tags" => {
            if r.text.trim().is_empty() {
                return Err("Введите настройки кодирования".into());
            }
        }
        "import" => {
            if !Path::new(&r.audio_folder).is_absolute()
                || !Path::new(&r.audio_folder).is_dir()
                || !AUDIO.contains(&r.audio_ext.as_str())
            {
                return Err("Выберите папку аудио и расширение".into());
            }
        }
        "folders" | "collect" | "clear_tags" | "attachments" | "crc" | "remove_audio" => {}
        _ => return Err("Неизвестная операция".into()),
    }
    Ok(())
}
pub(crate) fn scan(r: &Request) -> Result<Vec<Row>, String> {
    validate(r)?;
    let root = Path::new(&r.root);
    if !root.is_absolute() || !root.exists() {
        return Err("Укажите существующий абсолютный путь".into());
    }
    let mut rows = vec![];
    if r.kind == "folders" {
        if !root.is_dir() {
            return Err("Выберите папку".into());
        }
        let mut seen = HashSet::new();
        for line in r.text.lines().filter(|l| !l.trim().is_empty()) {
            let value = line
                .split_whitespace()
                .last()
                .ok_or("Пустая строка задержки")?;
            if matches!(value, "—" | "–" | "-") { continue; }
            let d = model::parse_delay(value)
                .ok_or_else(|| format!("Некорректная задержка: {value}"))?;
            if !seen.insert(d) {
                continue;
            }
            let name = format!("{d:+}");
            let output = root.join(&name);
            rows.push(Row {
                input: output.clone(),
                warning: output.exists().then(|| "Папка уже существует".into()),
                output,
                name,
                engine: "Папка".into(),
            });
        }
        return Ok(rows);
    }
    let mut paths = vec![];
    if root.is_file() {
        paths.push(root.to_path_buf());
    } else {
        files(
            root,
            r.recursive || r.kind == "collect" || (r.kind == "edit" && r.mode == "folder"),
            &mut paths,
        )?;
    }
    let base = if root.is_dir() {
        root
    } else {
        root.parent().ok_or("Некорректный исходный путь")?
    };
    for p in paths {
        let e = ext(&p);
        let n = stem(&p);
        let lower = n.to_lowercase();
        let parent = p.parent().ok_or("Некорректный исходный путь")?;
        if r.kind == "edit"
            && r.mode == "folder"
            && (parent.parent() != Some(base)
                || model::parse_delay(&parent.file_name().unwrap_or_default().to_string_lossy())
                    .is_none())
        {
            continue;
        }
        let audio = AUDIO.contains(&e.as_str());
        let vid = VIDEO.contains(&e.as_str());
        let mat = MATROSKA.contains(&e.as_str());
        let (suffix, output_ext, engine) = match r.kind.as_str() {
            "manual_delay" if model::engine_for(&e, r.delay).is_some() => {
                ("-new", e.as_str(), "Задержка")
            }
            "edit" if EAC.contains(&e.as_str()) => (
                "_edited",
                if ["thd", "truehd", "dtshd", "w64"].contains(&e.as_str()) {
                    "flac"
                } else {
                    e.as_str()
                },
                "eac3to",
            ),
            "fps" if EAC.contains(&e.as_str()) => ("_fps", if r.format == "auto" { auto_fps_format(&e) } else { r.format.as_str() }, "eac3to"),
            "convert" if r.format == "mkv" && (vid || audio) && e != "mkv" => {
                ("", "mkv", "MKVToolNix")
            }
            "convert" if r.format == "mka" && (vid || audio) && e != "mka" => {
                ("", "mka", "MKVToolNix")
            }
            "convert" if r.format == "mp4" && vid && e != "mp4" => ("", "mp4", "FFmpeg"),
            "convert"
                if ["aac", "ac3", "qaac"].contains(&r.format.as_str())
                    && (audio
                        || vid
                        || (r.format == "aac"
                            && ["wma", "aiff", "aif", "ape"].contains(&e.as_str()))) =>
            {
                (
                    "_converted",
                    if r.format == "qaac" {
                        "m4a"
                    } else {
                        r.format.as_str()
                    },
                    if r.format == "qaac" { "QAAC" } else { "FFmpeg" },
                )
            }
            "encode" if vid => (
                if r.preset == "custom" && r.custom_codec == "av1_vulkan" {
                    "_av1"
                } else if is_hevc(r) {
                    "_hevc"
                } else {
                    "_h264"
                },
                encode_format(r),
                if r.preset == "custom" && r.custom_codec.ends_with("_vulkan") { "Vulkan" } else if r.preset == "custom" && r.custom_codec.starts_with("lib") { "CPU" } else { "NVENC" },
            ),
            "rename" if mat => ("_names", e.as_str(), "mkvpropedit"),
            "flags" if mat => ("_flags", e.as_str(), "mkvpropedit"),
            "tracks" if mat => ("_tracks", e.as_str(), "mkvmerge"),
            "tags" if mat => ("_tags", e.as_str(), "mkvpropedit"),
            "clear_tags" if mat => ("_no_tags", e.as_str(), "mkvmerge"),
            "attachments" if mat => ("_no_attachments", e.as_str(), "mkvmerge"),
            "crc" if mat => ("_no_crc", e.as_str(), "FFmpeg"),
            "remove_audio" if vid || e == "flv" => (
                "_no_audio",
                if r.format == "source" {
                    e.as_str()
                } else {
                    "mkv"
                },
                "FFmpeg",
            ),
            "import" if vid => ("_mux", "mkv", "mkvmerge"),
            "collect" if lower.ends_with("-new") && audio && parent != base => {
                ("", e.as_str(), "Перемещение")
            }
            _ => continue,
        };
        if root.is_dir()
            && r.kind != "collect"
            && !suffix.is_empty()
            && (lower.ends_with(suffix)
                || (r.kind == "remove_audio" && lower.ends_with("_noaudio")))
        {
            continue;
        }
        let output = if r.kind == "collect" {
            base.join(format!("{n}.{output_ext}"))
        } else if r.kind == "edit" && r.mode == "folder" {
            base.join(format!("{n}-new.{output_ext}"))
        } else {
            parent.join(format!("{n}{suffix}.{output_ext}"))
        };
        let warning = if output.exists() {
            Some("Результат уже существует".into())
        } else if r.kind == "import"
            && !Path::new(&r.audio_folder)
                .join(format!("{n}.{}", r.audio_ext))
                .is_file()
        {
            Some("Нет аудио с таким именем".into())
        } else {
            None
        };
        rows.push(Row {
            name: p
                .file_name()
                .ok_or("Некорректное имя файла")?
                .to_string_lossy()
                .into_owned(),
            input: p,
            output,
            engine: engine.into(),
            warning,
        });
    }
    let mut counts = HashMap::new();
    for row in &rows {
        *counts
            .entry(row.output.to_string_lossy().to_lowercase())
            .or_insert(0) += 1;
    }
    for row in &mut rows {
        if counts
            .get(&row.output.to_string_lossy().to_lowercase())
            .is_some_and(|count| *count > 1)
        {
            row.warning = Some("Конфликт имён результата".into());
        }
    }
    rows.sort_by(|a, b| a.input.cmp(&b.input));
    Ok(rows)
}
fn merge(mut c: Command, cancel: &AtomicBool, log: &Log) -> Result<(), String> {
    let mut child = c.spawn().map_err(|e| e.to_string())?;
    let threads = engine::collect(&mut child, "MKVToolNix", log);
    let result = loop {
        if cancel.load(Ordering::Relaxed) {
            engine::kill(&mut child);
            break Err("Отменено".into());
        }
        match child.try_wait() {
            Ok(Some(s)) if s.success() || s.code() == Some(1) => {
                if !s.success() {
                    log("MKVToolNix: завершено с предупреждениями".into(), false);
                }
                break Ok(());
            }
            Ok(Some(s)) => break Err(format!("MKVToolNix: {s}")),
            Err(e) => {
                engine::kill(&mut child);
                break Err(e.to_string());
            }
            _ => std::thread::sleep(std::time::Duration::from_millis(100)),
        }
    };
    for t in threads {
        let _ = t.join();
    }
    result
}
fn ff_input(s: &Settings, cwd: &Path, p: &Path) -> Result<Command, String> {
    let mut c = engine::cmd(&s.tools.ffmpeg, cwd)?;
    c.args([
        "-hide_banner",
        "-nostdin",
        "-loglevel",
        "warning",
        "-stats",
        "-n",
        "-i",
    ])
    .arg(p);
    Ok(c)
}
#[derive(Debug, Serialize)]
pub(crate) struct TrackInfo {
    id: u64,
    kind: String,
    codec: String,
    name: String,
    language: String,
    default: bool,
}
pub(crate) fn track_info(path: &Path, settings: &Settings) -> Result<Vec<TrackInfo>, String> {
    if !path.is_file() || !path.is_absolute() {
        return Err("Выберите файл".into());
    }
    let mut command = engine::cmd(
        &settings.tools.mkvmerge,
        path.parent().ok_or("Некорректный исходный путь")?,
    )?;
    let output = command
        .arg("-J")
        .arg(path)
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let json: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    if json["container"]["recognized"] != true {
        return Err("Контейнер не распознан MKVToolNix".into());
    }
    let tracks = json["tracks"].as_array().ok_or("Нет списка дорожек")?;
    Ok(tracks
        .iter()
        .filter_map(|track| {
            Some(TrackInfo {
                id: track["id"].as_u64()?,
                kind: track["type"].as_str()?.into(),
                codec: track["codec"].as_str().unwrap_or("").into(),
                name: track["properties"]["track_name"]
                    .as_str()
                    .unwrap_or("")
                    .into(),
                language: track["properties"]["language"]
                    .as_str()
                    .unwrap_or("")
                    .into(),
                default: track["properties"]["default_track"]
                    .as_bool()
                    .unwrap_or(false),
            })
        })
        .collect())
}
fn qaac(
    row: &Row,
    request: &Request,
    settings: &Settings,
    temp: &Path,
    cwd: &Path,
    cancel: &AtomicBool,
    log: &Log,
) -> Result<(), String> {
    let mut ff = ff_input(settings, cwd, &row.input)?;
    ff.args([
        "-map",
        "0:a:0",
        "-vn",
        "-sn",
        "-dn",
        "-c:a",
        "pcm_s24le",
        "-f",
        "wav",
        "pipe:1",
    ]);
    let mut qaac_cmd = engine::cmd(&settings.tools.qaac, cwd)?;
    let (flag, val) = if request.mode == "tvbr" {
        ("--tvbr", request.quality)
    } else if request.mode == "cvbr" {
        ("--cvbr", request.bitrate)
    } else {
        let probe = Path::new(&settings.tools.ffmpeg).with_file_name("ffprobe.exe");
        let mut probe_cmd = engine::cmd(&probe.to_string_lossy(), cwd)?;
        let probe_output = probe_cmd
            .args([
                "-v",
                "error",
                "-select_streams",
                "a:0",
                "-show_entries",
                "stream=channels",
                "-of",
                "csv=p=0",
            ])
            .arg(&row.input)
            .output()
            .map_err(|e| e.to_string())?;
        let channels: u32 = String::from_utf8_lossy(&probe_output.stdout)
            .trim()
            .parse()
            .map_err(|_| "FFprobe: не определено число каналов")?;
        (
            "--cvbr",
            match (request.mode.as_str(), channels) {
                ("smart_hq", 3..=6) => 384,
                ("smart_hq", 7..) => 512,
                (_, 3..=6) => 192,
                _ => 256,
            },
        )
    };
    log(format!("QAAC: {flag} {val}"), false);
    qaac_cmd
        .args([flag, &val.to_string(), "--quality", &settings.qaac_encoder_quality.to_string(), "--ignorelength", "-", "-o"])
        .arg(temp);
    engine::run_pipeline(ff, qaac_cmd, "Нет WAV pipe", cancel, log)
}
fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn encode_format(r: &Request) -> &str {
    if r.format == "mp4" {
        "mp4"
    } else {
        "mkv"
    }
}
fn encode_input(c: &mut Command, r: &Request) {
    c.args(["-hide_banner", "-nostdin", "-loglevel", "warning", "-stats", "-n"]);
    if r.preset == "custom" && r.custom_codec.ends_with("_vulkan") {
        c.args(["-init_hw_device", "vulkan=vk:0", "-filter_hw_device", "vk"]);
    }
    if !r.gpu_decode.is_empty() && r.gpu_decode != "none" {
        c.args(["-hwaccel", &r.gpu_decode]);
    }
}
pub(crate) fn encode_preview(r: &Request) -> Result<String, String> {
    validate(r)?;
    if r.kind != "encode" {
        return Err("Ожидается пресет видео".into());
    }
    let mut c = Command::new("ffmpeg");
    encode_input(&mut c, r);
    c.args(["-i", "<источник>"]);
    nvenc_args(&mut c, r);
    c.arg(format!("<результат>.{}", encode_format(r)));
    Ok(c.get_args().map(|x| x.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" "))
}
pub(crate) fn test_encode(r: &Request, s: &Settings, source: Option<String>) -> Result<String, String> {
    let preview = encode_preview(r)?;
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let path = source.as_deref().map(Path::new);
    if path.is_none() && !["", "none", "auto"].contains(&r.gpu_decode.as_str()) {
        return Err("Для проверки аппаратного декодирования добавьте видео.".into());
    }
    let mut c = engine::cmd(&s.tools.ffmpeg, dir.path())?;
    encode_input(&mut c, r);
    if let Some(p) = path {
        if !p.is_absolute() || !p.is_file() {
            return Err("Исходное видео не найдено".into());
        }
        c.arg("-i").arg(p);
    } else {
        c.args(["-f", "lavfi", "-i", "testsrc2=size=1280x720:rate=24"]);
    }
    nvenc_args(&mut c, r);
    let output = dir.path().join("test").with_extension(encode_format(r));
    c.args(["-t", "1"]).arg(&output);
    use std::io::{Read, Seek, SeekFrom};
    let mut log = tempfile::tempfile().map_err(|e| e.to_string())?;
    c.stdout(log.try_clone().map_err(|e| e.to_string())?)
        .stderr(log.try_clone().map_err(|e| e.to_string())?);
    let mut child = c.spawn().map_err(|e| e.to_string())?;
    let start = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < std::time::Duration::from_secs(45) => std::thread::sleep(std::time::Duration::from_millis(100)),
            _ => {
                engine::kill(&mut child);
                return Err("FFmpeg: превышено время теста (45 с) или ошибка процесса".into());
            }
        }
    };
    log.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    log.take(131072).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    let details = String::from_utf8_lossy(&bytes);
    if !status.success() || !output.metadata().is_ok_and(|m| m.len() > 0) {
        return Err(format!("FFmpeg: {status}\n{preview}\n\n{details}"));
    }
    Ok(if source.is_some() { "Проверка на исходном видео прошла".into() } else { "Проверка на тестовом видео прошла (без проверки декодирования источника)".into() })
}
// Keep the exact four existing encoder presets in a testable argument builder.
fn nvenc_args(c: &mut Command, r: &Request) {
    let hevc = is_hevc(r);
    let balanced = r.preset.ends_with("balanced");
    if encode_format(r) == "mp4" {
        c.args(["-map", "0:v", "-map", "0:a?"]);
    } else {
        c.args(["-map", "0"]);
    }
    if r.preset == "custom" {
        if r.custom_codec.ends_with("_vulkan") { c.args(["-vf", "format=nv12,hwupload"]); }
        c.args(["-c", "copy", "-c:v", &r.custom_codec]);
        c.args(r.custom_args.split_whitespace());
        return;
    }
    c.args([
        "-c",
        "copy",
        "-c:v",
        if hevc { "hevc_nvenc" } else { "h264_nvenc" },
        "-preset",
        if balanced { "p5" } else { "p7" },
        "-tune",
        "hq",
        "-rc",
        "vbr",
        "-cq",
        &r.cq.to_string(),
        "-b:v",
        "0",
        "-multipass",
        if balanced { "qres" } else { "fullres" },
        "-rc-lookahead",
        if balanced { "20" } else { "32" },
        "-g",
        "240",
        "-bf",
        if hevc { "4" } else { "3" },
        "-b_ref_mode",
        "middle",
        "-spatial-aq",
        "1",
        "-aq-strength",
        if hevc { "6" } else { "12" },
        "-temporal-aq",
        "1",
        "-profile:v",
        if hevc { "main10" } else { "high" },
        "-pix_fmt",
        if hevc { "p010le" } else { "yuv420p" },
    ]);
    if hevc {
        c.args(["-tier", "high"]);
    } else {
        c.args(["-level", "4.1"]);
    }
}

pub(crate) fn execute(
    row: &Row,
    r: &Request,
    s: &Settings,
    cancel: &AtomicBool,
    log: &Log,
) -> Result<(), String> {
    validate(r)?;
    s.validate()?;
    if cancel.load(Ordering::Relaxed) {
        return Err("Отменено".into());
    }
    if row.output.exists() {
        return Err("Результат уже существует".into());
    }
    if r.kind == "folders" {
        return fs::create_dir(&row.output).map_err(|e| e.to_string());
    }
    if r.kind == "manual_delay" {
        let task = Task {
            input: row.input.clone(),
            output: row.output.clone(),
            name: row.name.clone(),
            folder: String::new(),
            delay: r.delay,
            engine: model::engine_for(&ext(&row.input), r.delay).ok_or("Формат")?,
            warning: None,
        };
        return engine::execute(&task, s, cancel, log);
    }
    if r.kind == "remove_audio" {
        let probe = Path::new(&s.tools.ffmpeg).with_file_name(if cfg!(windows) {
            "ffprobe.exe"
        } else {
            "ffprobe"
        });
        let mut c = engine::cmd(
            &probe.to_string_lossy(),
            row.input.parent().ok_or("Некорректный путь")?,
        )?;
        let result = c
            .args([
                "-v",
                "error",
                "-select_streams",
                "a",
                "-show_entries",
                "stream=index",
                "-of",
                "csv=p=0",
            ])
            .arg(&row.input)
            .output()
            .map_err(|e| e.to_string())?;
        if !result.status.success() {
            return Err(format!(
                "FFprobe: {}",
                String::from_utf8_lossy(&result.stderr)
            ));
        }
        if result.stdout.iter().all(u8::is_ascii_whitespace) {
            log(format!("Пропущено: нет аудио — {}", row.name), false);
            return Ok(());
        }
    }
    let folder = tempfile::Builder::new()
        .prefix(".dub-")
        .tempdir_in(row.output.parent().ok_or("Некорректный выходной путь")?)
        .map_err(|e| e.to_string())?;
    let cwd = folder.path();
    let temp = cwd.join("result").with_extension(ext(&row.output));
    match r.kind.as_str() {
        "collect" => {
            fs::copy(&row.input, &temp).map_err(|e| e.to_string())?;
        }
        "fps" | "edit" => {
            let mut c = engine::cmd(&s.tools.eac3to, cwd)?;
            engine::eac_path(&mut c, &row.input);
            engine::eac_path(&mut c, &temp);
            if r.kind == "fps" {
                c.arg(format!("-changeTo{}", checked_fps(&r.to_fps)?))
                    .arg(format!("-{}", checked_fps(&r.from_fps)?));
            } else {
                let delay = if r.mode == "folder" {
                    model::parse_delay(
                        &row.input
                            .parent()
                            .ok_or("Некорректный исходный путь")?
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy(),
                    )
                    .ok_or("Имя папки не содержит задержку")?
                } else {
                    r.delay
                };
                c.arg(format!("-edit={},{:+}ms", r.timestamp, delay));
            }
            c.arg("-progressnumbers");
            engine::eac_audio_options(&mut c, s, &row.input, &temp)?;
            engine::single(c, "eac3to", cancel, log)?;
        }
        "convert" if r.format == "qaac" => qaac(row, r, s, &temp, cwd, cancel, log)?,
        "convert" if ["mp4", "aac", "ac3"].contains(&r.format.as_str()) => {
            let mut c = ff_input(s, cwd, &row.input)?;
            if r.format == "mp4" {
                c.args([
                    "-map",
                    "0:v?",
                    "-map",
                    "0:a?",
                    "-c",
                    "copy",
                    "-movflags",
                    "+faststart",
                ]);
            } else {
                c.args([
                    "-map",
                    "0:a:0",
                    "-vn",
                    "-sn",
                    "-dn",
                    "-c:a",
                    &r.format,
                ]);
                if r.ffmpeg_mode == "vbr" {
                    c.args(["-q:a", &r.ffmpeg_quality.to_string()]);
                } else {
                    let bitrate = if r.ffmpeg_mode.starts_with("smart") {
                        smart_audio_bitrate(&r.format, r.ffmpeg_mode == "smart_hq", audio_channels(s, cwd, &row.input)?)?
                    } else { r.bitrate };
                    c.args(["-b:a", &format!("{bitrate}k")]);
                }
            }
            c.arg(&temp);
            engine::single(c, "FFmpeg", cancel, log)?;
        }
        "encode" | "remove_audio" | "crc" => {
            let mut c = if r.kind == "encode" {
                let mut c = engine::cmd(&s.tools.ffmpeg, cwd)?;
                encode_input(&mut c, r);
                c.arg("-i").arg(&row.input);
                c
            } else {
                ff_input(s, cwd, &row.input)?
            };
            if r.kind == "crc" {
                c.args([
                    "-map",
                    "0",
                    "-c",
                    "copy",
                    "-f",
                    "matroska",
                    "-write_crc32",
                    "0",
                ]);
            } else if r.kind == "remove_audio" {
                if r.keep_other {
                    c.args(["-map", "0", "-map", "-0:a?", "-c", "copy"]);
                } else {
                    c.args(["-map", "0:v", "-c:v", "copy", "-an"]);
                }
            } else {
                nvenc_args(&mut c, r);
            }
            c.arg(&temp);
            engine::single(c, "FFmpeg", cancel, log)?;
        }
        "rename" | "flags" | "tags" => {
            fs::copy(&row.input, &temp).map_err(|e| e.to_string())?;
            let mut c = engine::cmd(&s.tools.mkvpropedit, cwd)?;
            c.arg(&temp);
            if r.kind == "tags" {
                let tag = cwd.join("tags.xml");
                fs::write(&tag,format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><Tags><Tag><Targets/><Simple><Name>Encoding settings</Name><String>{}</String></Simple></Tag></Tags>",xml(&r.text))).map_err(|e|e.to_string())?;
                c.arg("--tags").arg(format!("track:v1:{}", tag.display()));
            } else {
                for (id, value) in pairs(if r.kind == "rename" {
                    &r.text
                } else {
                    &r.defaults
                })? {
                    c.arg("--edit")
                        .arg(format!(
                            "track:{}{}",
                            if r.kind == "rename" { "a" } else { "" },
                            id
                        ))
                        .arg("--set")
                        .arg(format!(
                            "{}={value}",
                            if r.kind == "rename" {
                                "name"
                            } else {
                                "flag-default"
                            }
                        ));
                }
            }
            engine::single(c, "mkvpropedit", cancel, log)?;
        }
        _ => {
            let mut c = engine::cmd(&s.tools.mkvmerge, cwd)?;
            c.arg("-o").arg(&temp);
            match r.kind.as_str() {
                "convert" if r.format == "mka" => {
                    c.args([
                        "--no-video",
                        "--no-subtitles",
                        "--no-attachments",
                        "--no-buttons",
                    ]);
                }
                "clear_tags" => {
                    c.args([
                        "--no-global-tags",
                        "--no-track-tags",
                        "--disable-track-statistics-tags",
                    ]);
                }
                "attachments" => {
                    c.arg("--no-attachments");
                }
                "tracks" => {
                    let tracks = track_info(&row.input, s)?;
                    let ids: HashSet<_> = tracks.iter().map(|t| t.id).collect();
                    for lines in [&r.text, &r.defaults, &r.languages, &r.dimensions] {
                        for (id, _) in pairs(lines)? {
                            if !ids.contains(&id.parse::<u64>().map_err(|_| "ID")?) {
                                return Err(format!("Дорожка ID {id} отсутствует"));
                            }
                        }
                    }
                    if !r.order.trim().is_empty() {
                        for id in r.order.split(',') {
                            if !ids.contains(&id.trim().parse::<u64>().map_err(|_| "ID")?) {
                                return Err(format!("Дорожка ID {id} отсутствует"));
                            }
                        }
                    }
                    if !r.order.trim().is_empty() {
                        c.arg("--track-order").arg(
                            r.order
                                .split(',')
                                .map(|v| format!("0:{}", v.trim()))
                                .collect::<Vec<_>>()
                                .join(","),
                        );
                    }
                    for (flag, lines) in [
                        ("--track-name", &r.text),
                        ("--default-track-flag", &r.defaults),
                        ("--language", &r.languages),
                        ("--display-dimensions", &r.dimensions),
                    ] {
                        for (id, v) in pairs(lines)? {
                            c.arg(flag).arg(format!("{id}:{v}"));
                        }
                    }
                }
                "import" => {
                    let tracks = track_info(&row.input, s)?;
                    let external = Path::new(&r.audio_folder).join(format!(
                        "{}.{}",
                        stem(&row.input),
                        r.audio_ext
                    ));
                    let audio = track_info(&external, s)?;
                    let first = audio
                        .iter()
                        .find(|t| t.kind == "audio")
                        .ok_or("Нет внешней аудиодорожки")?;
                    let mut order: Vec<_> = tracks
                        .iter()
                        .filter(|t| t.kind == "video")
                        .map(|t| format!("0:{}", t.id))
                        .collect();
                    order.push(format!("1:{}", first.id));
                    order.extend(
                        tracks
                            .iter()
                            .filter(|t| t.kind != "video")
                            .map(|t| format!("0:{}", t.id)),
                    );
                    c.arg("--track-order")
                        .arg(order.join(","))
                        .args(["--disable-track-statistics-tags", "--no-global-tags"]);
                    for t in &tracks {
                        if t.kind == "audio" {
                            c.arg("--default-track-flag").arg(format!("{}:no", t.id));
                        }
                    }
                    if !r.video_language.trim().is_empty() {
                        for t in &tracks {
                            if t.kind == "video" {
                                c.arg("--language")
                                    .arg(format!("{}:{}", t.id, r.video_language));
                            }
                        }
                    }
                    c.arg(&row.input)
                        .arg("--audio-tracks")
                        .arg(first.id.to_string())
                        .args([
                            "--no-video",
                            "--no-subtitles",
                            "--no-attachments",
                            "--no-chapters",
                            "--no-global-tags",
                            "--language",
                        ])
                        .arg(format!("{}:{}", first.id, r.language))
                        .arg("--default-track-flag")
                        .arg(format!("{}:yes", first.id))
                        .arg(external);
                    merge(c, cancel, log)?;
                    if cancel.load(Ordering::Relaxed) {
                        return Err("Отменено".into());
                    }
                    return engine::publish(&temp, &row.output);
                }
                _ => {}
            }
            c.arg(&row.input);
            merge(c, cancel, log)?;
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("Отменено".into());
    }
    engine::publish(&temp, &row.output)?;
    if r.kind == "collect" {
        fs::remove_file(&row.input)
            .map_err(|e| format!("Копия сохранена, исходник не удалён: {e}"))?;
    }
    Ok(())
}
pub(crate) fn read_delay_file(path: &str) -> Result<String, String> {
    let p = Path::new(path);
    if !p.is_absolute()
        || ext(p) != "txt"
        || fs::metadata(p).map_err(|e| e.to_string())?.len() > 1_000_000
    {
        return Err("Выберите TXT до 1 МБ".into());
    }
    let data = fs::read(p).map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&data)
        .trim_start_matches('\u{feff}')
        .into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    #[test]
    fn fps_and_pairs() {
        assert_eq!(checked_fps("23.976").unwrap(), "23.976");
        assert!(checked_fps("NaN").is_err());
        assert_eq!(pairs("1=MVO | Test").unwrap()[0].1, "MVO | Test");
    }
    #[test]
    fn scans_without_overwrite() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("a.mp4"), b"x").unwrap();
        let r = Request {
            root: d.path().to_string_lossy().into(),
            kind: "convert".into(),
            format: "mkv".into(),
            ..Default::default()
        };
        assert_eq!(scan(&r).unwrap().len(), 1);
        fs::write(d.path().join("a.mkv"), b"x").unwrap();
        assert!(scan(&r).unwrap()[0].warning.is_some());
    }
    #[test]
    fn folder_dedup() {
        let d = tempfile::tempdir().unwrap();
        let r = Request {
            root: d.path().to_string_lossy().into(),
            kind: "folders".into(),
            text: "1 +0008\n2 +8\n3 -25\n4 —".into(),
            ..Default::default()
        };
        assert_eq!(scan(&r).unwrap().len(), 2);
    }
    #[test]
    fn nvenc_presets_keep_exact_cli_arguments() {
        for (preset, codec, speed, pass, look, bf, aq, profile, pixel, extra) in [
            (
                "h264_max",
                "h264_nvenc",
                "p7",
                "fullres",
                "32",
                "3",
                "12",
                "high",
                "yuv420p",
                ["-level", "4.1"],
            ),
            (
                "h264_balanced",
                "h264_nvenc",
                "p5",
                "qres",
                "20",
                "3",
                "12",
                "high",
                "yuv420p",
                ["-level", "4.1"],
            ),
            (
                "hevc_main10",
                "hevc_nvenc",
                "p7",
                "fullres",
                "32",
                "4",
                "6",
                "main10",
                "p010le",
                ["-tier", "high"],
            ),
            (
                "hevc_balanced",
                "hevc_nvenc",
                "p5",
                "qres",
                "20",
                "4",
                "6",
                "main10",
                "p010le",
                ["-tier", "high"],
            ),
        ] {
            let mut command = Command::new("ffmpeg");
            let r = Request {
                preset: preset.into(),
                cq: 15,
                ..Default::default()
            };
            nvenc_args(&mut command, &r);
            let expected = [
                "-map",
                "0",
                "-c",
                "copy",
                "-c:v",
                codec,
                "-preset",
                speed,
                "-tune",
                "hq",
                "-rc",
                "vbr",
                "-cq",
                "15",
                "-b:v",
                "0",
                "-multipass",
                pass,
                "-rc-lookahead",
                look,
                "-g",
                "240",
                "-bf",
                bf,
                "-b_ref_mode",
                "middle",
                "-spatial-aq",
                "1",
                "-aq-strength",
                aq,
                "-temporal-aq",
                "1",
                "-profile:v",
                profile,
                "-pix_fmt",
                pixel,
                extra[0],
                extra[1],
            ];
            assert!(command.get_args().eq(expected), "{preset}");
        }
    }

    #[test]
    fn encode_preview_and_mp4_scan_use_same_options() {
        let d = tempfile::tempdir().unwrap();
        let input = d.path().join("test.mkv");
        fs::write(&input, b"video").unwrap();
        let mut r = Request {
            kind: "encode".into(),
            root: input.to_string_lossy().into(),
            preset: "hevc_main10".into(),
            cq: 15,
            format: "mp4".into(),
            gpu_decode: "cuda".into(),
            ..Default::default()
        };
        let preview = encode_preview(&r).unwrap();
        assert!(preview.contains("-hwaccel cuda -i <источник>"));
        assert!(preview.contains("-map 0:v -map 0:a? -c copy -c:v hevc_nvenc"));
        assert!(preview.ends_with("<результат>.mp4"));
        assert_eq!(scan(&r).unwrap()[0].output, d.path().join("test_hevc.mp4"));
        r.gpu_decode = "none".into();
        r.format = "mkv".into();
        let preview = encode_preview(&r).unwrap();
        assert!(!preview.contains("-hwaccel"));
        assert!(preview.contains("-map 0 -c copy"));
        r.gpu_decode = "bad".into();
        assert!(encode_preview(&r).is_err());
        r.gpu_decode = "none".into();
        r.cq = 0;
        assert!(encode_preview(&r).is_err());
    }

    #[test]
    fn aac_200_kbps_script_extra_formats() {
        let d = tempfile::tempdir().unwrap();
        for ext in ["wma", "aiff", "aif", "ape"] {
            let path = d.path().join(format!("test.{ext}"));
            fs::write(&path, b"sample").unwrap();
            let request = Request {
                kind: "convert".into(),
                format: "aac".into(),
                bitrate: 200,
                root: path.to_string_lossy().into(),
                ..Default::default()
            };
            let rows = scan(&request).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].output.extension().unwrap(), "aac");
        }
    }
    #[test]
    #[ignore = "requires installed FFmpeg"]
    fn aac_200_real_smoke() {
        let d = tempfile::tempdir().unwrap();
        let source = d.path().join("test !.aiff");
        let ff = std::env::var("DUB_TEST_FFMPEG").expect("FFmpeg path");
        let mut settings = Settings::default();
        settings.tools.ffmpeg = ff.clone();
        assert!(Command::new(&ff)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "anullsrc=r=48000:cl=stereo",
                "-t",
                "1",
                "-c:a",
                "pcm_s16be"
            ])
            .arg(&source)
            .status()
            .unwrap()
            .success());
        let request = Request {
            kind: "convert".into(),
            format: "aac".into(),
            bitrate: 200,
            root: source.to_string_lossy().into(),
            ..Default::default()
        };
        let rows = scan(&request).unwrap();
        let log: Log = std::sync::Arc::new(|_, _| {});
        execute(&rows[0], &request, &settings, &AtomicBool::new(false), &log).unwrap();
        assert!(source.exists());
        assert!(fs::metadata(&rows[0].output).unwrap().len() > 0);
        assert!(execute(&rows[0], &request, &settings, &AtomicBool::new(false), &log).is_err());
    }
    #[test]
    fn operation_plan_contract() {
        let d = tempfile::tempdir().unwrap();
        let video = d.path().join("Тест ! +.mkv");
        let audio = d.path().join("Тест ! +.flac");
        fs::write(&video, b"video").unwrap();
        fs::write(&audio, b"audio").unwrap();
        let base = Request {
            root: video.to_string_lossy().into(),
            bitrate: 192,
            quality: 91,
            mode: "tvbr".into(),
            text: "1=Test".into(),
            defaults: "2=1".into(),
            language: "rus".into(),
            audio_folder: d.path().to_string_lossy().into(),
            audio_ext: "flac".into(),
            keep_other: true,
            ..Default::default()
        };
        for (kind, format, preset, cq, expected) in [
            ("convert", "mka", "", 0, "Тест ! +.mka"),
            ("convert", "mp4", "", 0, "Тест ! +.mp4"),
            ("convert", "qaac", "", 0, "Тест ! +_converted.m4a"),
            ("convert", "aac", "", 0, "Тест ! +_converted.aac"),
            ("convert", "ac3", "", 0, "Тест ! +_converted.ac3"),
            ("rename", "", "", 0, "Тест ! +_names.mkv"),
            ("flags", "", "", 0, "Тест ! +_flags.mkv"),
            ("tracks", "", "", 0, "Тест ! +_tracks.mkv"),
            ("tags", "", "", 0, "Тест ! +_tags.mkv"),
            ("clear_tags", "", "", 0, "Тест ! +_no_tags.mkv"),
            ("attachments", "", "", 0, "Тест ! +_no_attachments.mkv"),
            ("crc", "", "", 0, "Тест ! +_no_crc.mkv"),
            ("remove_audio", "", "", 0, "Тест ! +_no_audio.mkv"),
            ("import", "", "", 0, "Тест ! +_mux.mkv"),
            ("encode", "", "hevc_main10", 15, "Тест ! +_hevc.mkv"),
            ("encode", "", "hevc_balanced", 15, "Тест ! +_hevc.mkv"),
            ("encode", "", "h264_max", 16, "Тест ! +_h264.mkv"),
            ("encode", "", "h264_balanced", 16, "Тест ! +_h264.mkv"),
        ] {
            let r = Request {
                kind: kind.into(),
                format: format.into(),
                preset: preset.into(),
                cq,
                ..base.clone()
            };
            let rows = scan(&r).unwrap();
            assert_eq!(rows.len(), 1, "{kind} {format}");
            assert_eq!(rows[0].output, d.path().join(expected));
            assert!(rows[0].warning.is_none());
        }
        for (kind, expected) in [
            ("manual_delay", "Тест ! +-new.flac"),
            ("edit", "Тест ! +_edited.flac"),
            ("fps", "Тест ! +_fps.flac"),
            ("convert", "Тест ! +.mkv"),
        ] {
            let r = Request {
                root: audio.to_string_lossy().into(),
                kind: kind.into(),
                delay: -100,
                timestamp: "0:00:01.000".into(),
                from_fps: "23.976".into(),
                to_fps: "24".into(),
                format: if kind == "convert" {
                    "mkv".into()
                } else {
                    "flac".into()
                },
                ..base.clone()
            };
            let rows = scan(&r).unwrap();
            assert_eq!(rows[0].output, d.path().join(expected));
        }
    }

    #[test]
    fn read_delay_txt_keeps_line_format_and_removes_bom() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("delay.txt");
        fs::write(&path, "\u{feff}1 +120\r\n2 -157").unwrap();
        assert_eq!(
            read_delay_file(path.to_str().unwrap()).unwrap(),
            "1 +120\r\n2 -157"
        );
        assert!(read_delay_file("relative.txt").is_err());
    }

    #[test]
    #[ignore = "requires the locally installed multimedia tools"]
    fn multimedia_smoke() {
        let d = tempfile::tempdir().unwrap();
        let s = Settings::for_tool_tests();
        let input = d.path().join("sample ! +.mkv");
        let audio = d.path().join("sample ! +.flac");
        let status = Command::new(&s.tools.ffmpeg)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "color=c=blue:s=640x360:r=24",
                "-f",
                "lavfi",
                "-i",
                "anullsrc=r=48000:cl=stereo",
                "-t",
                "1",
                "-c:v",
                "libx264",
                "-c:a",
                "aac",
            ])
            .arg(&input)
            .status()
            .unwrap();
        assert!(status.success());
        let status = Command::new(&s.tools.ffmpeg)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "anullsrc=r=48000:cl=stereo",
                "-t",
                "1",
                "-c:a",
                "flac",
            ])
            .arg(&audio)
            .status()
            .unwrap();
        assert!(status.success());
        let log: Log = Arc::new(|m, _| eprintln!("{m}"));
        let stop = AtomicBool::new(false);
        let req = Request {
            root: input.to_string_lossy().into(),
            bitrate: 192,
            quality: 91,
            mode: "tvbr".into(),
            text: "1=Test Audio".into(),
            defaults: "2=1".into(),
            language: "rus".into(),
            audio_folder: d.path().to_string_lossy().into(),
            audio_ext: "flac".into(),
            keep_other: true,
            ..Default::default()
        };
        for (kind, format, preset, cq) in [
            ("convert", "mka", "", 0),
            ("convert", "mp4", "", 0),
            ("convert", "qaac", "", 0),
            ("convert", "aac", "", 0),
            ("convert", "ac3", "", 0),
            ("rename", "", "", 0),
            ("flags", "", "", 0),
            ("tags", "", "", 0),
            ("clear_tags", "", "", 0),
            ("attachments", "", "", 0),
            ("crc", "", "", 0),
            ("remove_audio", "", "", 0),
            ("import", "", "", 0),
            ("encode", "", "h264_max", 16),
            ("encode", "", "hevc_main10", 15),
        ] {
            let mut r = req.clone();
            r.kind = kind.into();
            r.format = format.into();
            r.preset = preset.into();
            r.cq = cq;
            if kind == "tags" {
                r.text = "Encoding: test & <tag>".into();
            }
            let rows = scan(&r).unwrap();
            assert_eq!(rows.len(), 1, "{kind} {format}");
            execute(&rows[0], &r, &s, &stop, &log)
                .unwrap_or_else(|e| panic!("{kind} {format} {preset}: {e}"));
            assert!(rows[0].output.metadata().unwrap().len() > 0);
            if kind == "rename" {
                assert_eq!(
                    track_info(&rows[0].output, &s)
                        .unwrap()
                        .iter()
                        .find(|t| t.kind == "audio")
                        .unwrap()
                        .name,
                    "Test Audio"
                );
            }
            if kind == "import" {
                let tracks = track_info(&rows[0].output, &s).unwrap();
                assert_eq!(tracks.iter().filter(|t| t.kind == "audio").count(), 2);
                assert_eq!(
                    tracks
                        .iter()
                        .filter(|t| t.kind == "audio" && t.default)
                        .count(),
                    1
                );
            }
        }
        let mut r = req;
        r.kind = "tracks".into();
        r.text = "1=Changed".into();
        r.order = "0,1".into();
        r.defaults = "1=1".into();
        r.languages = "1=rus".into();
        let row = scan(&r).unwrap().remove(0);
        execute(&row, &r, &s, &stop, &log).unwrap();
        r.kind = "convert".into();
        r.format = "mkv".into();
        r.root = d.path().join("sample ! +.mp4").to_string_lossy().into();
        let row = scan(&r).unwrap().remove(0);
        assert!(row.warning.is_some());
        assert!(input.exists());
        assert!(audio.exists());
    }
    #[test]
    #[ignore = "requires installed FFmpeg and FFprobe"]
    fn remove_audio_smoke() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        let input = root.join("movie !.mp4");
        let ff = std::env::var("DUB_TEST_FFMPEG").expect("FFmpeg path");
        let mut s = Settings::default();
        s.tools.ffmpeg = ff.clone();
        let status = Command::new(&ff)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "color=s=64x64:r=24",
                "-f",
                "lavfi",
                "-i",
                "anullsrc=r=48000:cl=mono",
                "-t",
                "1",
                "-c:v",
                "mpeg4",
                "-c:a",
                "aac",
            ])
            .arg(&input)
            .status()
            .unwrap();
        assert!(status.success());
        let r = Request {
            kind: "remove_audio".into(),
            root: input.to_string_lossy().into_owned(),
            format: "source".into(),
            ..Default::default()
        };
        let rows = scan(&r).unwrap();
        assert_eq!(rows.len(), 1);
        let log: Log = std::sync::Arc::new(|_, _| {});
        execute(&rows[0], &r, &s, &AtomicBool::new(false), &log).unwrap();
        assert!(input.exists());
        assert!(rows[0].output.exists());
        assert_eq!(ext(&rows[0].output), "mp4");
        let mut r2 = r.clone();
        r2.root = rows[0].output.to_string_lossy().into_owned();
        let rows2 = scan(&r2).unwrap();
        execute(&rows2[0], &r2, &s, &AtomicBool::new(false), &log).unwrap();
        assert!(!rows2[0].output.exists());
        assert!(execute(&rows[0], &r, &s, &AtomicBool::new(false), &log).is_err());
    }
}

#[cfg(test)]
mod custom_preset_tests {
    use super::*;
    #[test]
    fn custom_preset_protects_inputs_and_outputs() {
        let mut r = Request {kind:"encode".into(), preset:"custom".into(), custom_codec:"hevc_nvenc".into(),custom_args:"-preset p7 -cq 15 -rc:v:0 vbr".into(), ..Default::default()};
        let preview=encode_preview(&r).unwrap();
        assert!(preview.contains("hevc_nvenc"));
        assert!(preview.contains("-cq 15"));
        for invalid in ["-i input.mkv", "-y 1", "-cq -y", "-preset p7 output.mkv", "-report 1"] {
            r.custom_args=invalid.into();
            assert!(encode_preview(&r).is_err());
        }
    }
    #[test]
    fn vulkan_and_cpu_presets_keep_managed_input_and_output() {
        let mut r = Request {kind:"encode".into(), preset:"custom".into(), custom_codec:"hevc_vulkan".into(),custom_args:"-b:v 6M".into(),gpu_decode:"none".into(), ..Default::default()};
        let preview = encode_preview(&r).unwrap();
        assert!(preview.contains("-init_hw_device vulkan=vk:0 -filter_hw_device vk"));
        assert!(preview.contains("-vf format=nv12,hwupload -c copy -c:v hevc_vulkan"));
        r.gpu_decode = "cuda".into();
        assert!(encode_preview(&r).is_err());
        r.gpu_decode = "none".into();
        r.custom_codec = "libx265".into();
        r.custom_args = "-preset medium -crf 20".into();
        let preview = encode_preview(&r).unwrap();
        assert!(preview.contains("-c:v libx265 -preset medium -crf 20"));
        assert!(!preview.contains("hwupload"));
    }
    #[test]
    fn audio_profiles_are_codec_specific() {
        let mut r=Request {format:"aac".into(),ffmpeg_mode:"vbr".into(),ffmpeg_quality:2,..Default::default()};
        assert!(validate_ffmpeg_audio(&r).is_ok());
        r.format="ac3".into();
        assert!(validate_ffmpeg_audio(&r).is_err());
        assert_eq!(smart_audio_bitrate("ac3",true,6).unwrap(),640);
        assert!(smart_audio_bitrate("ac3",true,8).is_err());
        assert_eq!(smart_audio_bitrate("aac",false,2).unwrap(),128);
    }
}

#[cfg(test)]
mod auto_fps_tests {
    use super::*;
    #[test]
    fn automatic_format_per_file() {
        let dir = tempfile::tempdir().unwrap();
        for (input, output) in [("ac3", "ac3"), ("flac", "flac"), ("aac", "flac"), ("thd", "flac"), ("w64", "w64")] {
            let file = dir.path().join(format!("sample_{input}.{input}"));
            fs::write(&file, b"test").unwrap();
            let r = Request { kind:"fps".into(), root:file.to_string_lossy().into(),format:"auto".into(),from_fps:"24".into(),to_fps:"25".into(),..Default::default() };
            assert_eq!(ext(&scan(&r).unwrap()[0].output), output);
        }
    }
}
