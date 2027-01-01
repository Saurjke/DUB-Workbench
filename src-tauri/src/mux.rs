//! Batch Matroska multiplexing. The workflow is inspired by MKV Muxing Batch GUI
//! and the Pheromir fork; command planning is independently implemented in Rust.
use crate::{
    engine::{self, Log},
    model::Settings,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct TrackOptions {
    pub(crate) language: String,
    pub(crate) name: String,
    pub(crate) default: bool,
    pub(crate) forced: bool,
    pub(crate) commentary: bool,
    pub(crate) delay: i64,
    pub(crate) compression: String,
    pub(crate) position: usize,
}
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct OldTrack {
    pub(crate) id: u64,
    pub(crate) keep: bool,
    pub(crate) language: String,
    pub(crate) name: String,
    pub(crate) default: bool,
    pub(crate) forced: bool,
    pub(crate) commentary: bool,
}
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct Video {
    pub(crate) path: String,
    pub(crate) edits: Vec<OldTrack>,
}
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct Group {
    pub(crate) kind: String,
    pub(crate) files: Vec<Option<String>>,
    pub(crate) options: TrackOptions,
    pub(crate) overrides: Vec<Option<TrackOptions>>,
}
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub(crate) struct Request {
    pub(crate) videos: Vec<Video>,
    pub(crate) groups: Vec<Group>,
    pub(crate) chapters: Vec<Option<String>>,
    pub(crate) attachments: Vec<String>,
    pub(crate) per_video_attachments: Vec<Vec<String>>,
    pub(crate) destination: String,
    pub(crate) remove_audio: bool,
    pub(crate) remove_subtitles: bool,
    pub(crate) audio_keep: String,
    pub(crate) subtitle_keep: String,
    pub(crate) audio_default: String,
    pub(crate) subtitle_default: String,
    pub(crate) audio_forced: String,
    pub(crate) subtitle_forced: String,
    pub(crate) discard_chapters: bool,
    pub(crate) discard_attachments: bool,
    pub(crate) dedup_attachments: bool,
    pub(crate) title_mode: String,
    pub(crate) title: String,
    pub(crate) no_date: bool,
    pub(crate) source_compression: String,
    pub(crate) video_name: Option<String>,
    pub(crate) video_language: Option<String>,
    pub(crate) fps: String,
    pub(crate) abort_on_error: bool,
    pub(crate) remove_crc: bool,
    pub(crate) add_crc: bool,
    pub(crate) keep_log: bool,
    pub(crate) require_audio: Option<bool>,
    pub(crate) filename_template: String,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct InfoTrack {
    pub(crate) id: u64,
    #[serde(rename = "type")]
    pub(crate) kind: String,
    pub(crate) codec: String,
    pub(crate) name: String,
    pub(crate) language: String,
    pub(crate) default: bool,
    pub(crate) forced: bool,
    pub(crate) commentary: bool,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct Info {
    pub(crate) tracks: Vec<InfoTrack>,
    pub(crate) attachments: Vec<String>,
    pub(crate) details: serde_json::Value,
}
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Job {
    pub(crate) input: String,
    pub(crate) output: String,
    pub(crate) args: Vec<String>,
    pub(crate) warning: Option<String>,
    pub(crate) input_size: u64,
    pub(crate) audio_count: usize,
}
fn path_file(s: &str) -> Result<&Path, String> {
    let p = Path::new(s);
    if !p.is_absolute() || !p.is_file() {
        return Err(format!("Файл не найден: {s}"));
    }
    Ok(p)
}
pub(crate) fn inspect(s: &str, settings: &Settings) -> Result<Info, String> {
    let p = path_file(s)?;
    crate::mux_cache::identify(p, Path::new(&settings.tools.mkvmerge), || inspect_uncached(s, settings))
}
fn inspect_uncached(s: &str, settings: &Settings) -> Result<Info,String> {
    let p = path_file(s)?;
    let mut c = engine::cmd(
        &settings.tools.mkvmerge,
        p.parent().ok_or("Нет родительской папки")?,
    )?;
    let result = c.arg("-J").arg(p).output().map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(format!(
            "mkvmerge -J: {}",
            crate::tool_output::decode(&result.stderr)
        ));
    }
    let json: serde_json::Value =
        serde_json::from_slice(&result.stdout).map_err(|e| e.to_string())?;
    if json["container"]["recognized"] != true || json["container"]["supported"] == false {
        return Err(format!("Неподдерживаемый контейнер: {s}"));
    }
    let tracks = json["tracks"]
        .as_array()
        .ok_or("Нет списка дорожек")?
        .iter()
        .filter_map(|t| {
            let p = &t["properties"];
            Some(InfoTrack {
                id: t["id"].as_u64()?,
                kind: t["type"].as_str()?.into(),
                codec: t["codec"].as_str().unwrap_or("").into(),
                name: p["track_name"].as_str().unwrap_or("").into(),
                language: p["language"]
                    .as_str()
                    .or_else(|| p["language_ietf"].as_str())
                    .unwrap_or("und")
                    .into(),
                default: p["default_track"].as_bool().unwrap_or(false),
                forced: p["forced_track"].as_bool().unwrap_or(false),
                commentary: p["flag_commentary"].as_bool().unwrap_or(false),
            })
        })
        .collect();
    let attachments = json["attachments"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a["file_name"].as_str().map(str::to_owned))
        .collect();
    Ok(Info {
        tracks,
        attachments,
        details: json,
    })
}
fn extensions(kind: &str) -> Result<&'static [&'static str], String> {
    match kind {
        "video" => Ok(&[
            "avi", "mkv", "mp4", "m4v", "mov", "mpeg", "mpg", "ts", "m2ts", "ogg", "ogm", "h264",
            "h265", "hevc", "webm", "wmv",
        ]),
        "audio" => Ok(&[
            "aac", "ac3", "flac", "eac3", "mka", "m4a", "mp3", "dts", "dtsma", "dtshd", "thd",
            "truehd", "wav", "w64", "ogg", "opus",
        ]),
        "sync" => Ok(&["aac", "ac3", "flac", "eac3", "mka", "m4a", "mp3", "dts", "dtsma", "dtshd", "thd", "truehd", "wav", "w64", "ogg", "opus", "wma", "alac", "aiff", "aif", "avi", "mkv", "mp4", "m4v", "mov", "mpeg", "mpg", "ts", "m2ts", "ogm", "webm", "wmv"]),
        "subtitles" => Ok(&["ass", "srt", "ssa", "sup", "pgs", "mks", "vtt"]),
        "chapters" => Ok(&["xml", "txt"]),
        "attachment" => Ok(&[]),
        _ => Err("Неизвестный тип файла".into()),
    }
}
fn natural_key(s: &str) -> Vec<(bool, String)> {
    let mut parts = Vec::new();
    let mut buf = String::new();
    let mut digits = false;
    for c in s.to_lowercase().chars() {
        let d = c.is_ascii_digit();
        if !buf.is_empty() && d != digits {
            parts.push((
                digits,
                if digits {
                    format!(
                        "{:08}:{}",
                        buf.trim_start_matches('0').len(),
                        buf.trim_start_matches('0')
                    )
                } else {
                    std::mem::take(&mut buf)
                },
            ));
            buf.clear();
        }
        digits = d;
        buf.push(c);
    }
    if !buf.is_empty() {
        parts.push((
            digits,
            if digits {
                format!(
                    "{:08}:{}",
                    buf.trim_start_matches('0').len(),
                    buf.trim_start_matches('0')
                )
            } else {
                buf
            },
        ));
    }
    parts
}
pub(crate) fn list(path: &str, kind: &str, filter: &str) -> Result<Vec<String>, String> {
    let allowed = extensions(kind)?;
    let p = Path::new(path);
    if !p.is_absolute() || !p.exists() {
        return Err("Укажите абсолютный существующий путь".into());
    }
    let custom: HashSet<_> = filter
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|v| !v.is_empty())
        .map(|v| v.trim_start_matches('.').to_lowercase())
        .collect();
    let mut out = Vec::new();
    let mut add = |p: PathBuf| {
        let ext = p
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        if p.is_file()
            && (allowed.is_empty() || allowed.contains(&ext.as_str()))
            && (custom.is_empty() || custom.contains(&ext))
        {
            out.push(p.to_string_lossy().into_owned());
        }
    };
    if p.is_file() {
        add(p.to_path_buf());
    } else {
        for f in fs::read_dir(p).map_err(|e| e.to_string())? {
            let f = f.map_err(|e| e.to_string())?;
            add(f.path());
        }
    }
    out.sort_by_cached_key(|v| natural_key(v));
    Ok(out)
}
fn add(args: &mut Vec<String>, flag: &str, value: impl Into<String>) {
    args.push(flag.into());
    args.push(value.into());
}
fn flag(args: &mut Vec<String>, key: &str, id: u64, value: bool) {
    add(args, key, format!("{id}:{}", if value { 1 } else { 0 }));
}
// Preserve exact rational values and progressive/interlaced semantics.
fn fps_duration(input: &str) -> Result<String, String> {
    let input = input.trim();
    let (number, suffix) = if let Some(n) = input.strip_suffix("fps") {
        (n, "fps")
    } else if let Some(n) = input.strip_suffix('p') {
        (n, "p")
    } else if let Some(n) = input.strip_suffix('i') {
        (n, "i")
    } else {
        (input, "fps")
    };
    let parse = |n: &str| n.parse::<f64>().map_err(|_| "Некорректный FPS".to_owned());
    let value = if let Some((n, d)) = number.split_once('/') {
        parse(n)? / parse(d)?
    } else {
        parse(number)?
    };
    if !(1.0..=240.0).contains(&value)
        || !number
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '/')
    {
        return Err("FPS вне диапазона 1–240 или неверный формат".into());
    }
    Ok(format!("{number}{suffix}"))
}
fn normalized_language(code: &str) -> String {
    let code = code.to_ascii_lowercase();
    match code.as_str() {
        "sqi" => "alb",
        "hye" => "arm",
        "eus" => "baq",
        "mya" => "bur",
        "zho" => "chi",
        "ces" => "cze",
        "nld" => "dut",
        "fra" => "fre",
        "kat" => "geo",
        "deu" => "ger",
        "ell" => "gre",
        "isl" => "ice",
        "mkd" => "mac",
        "mri" => "mao",
        "msa" => "may",
        "fas" => "per",
        "ron" => "rum",
        "slk" => "slo",
        "bod" => "tib",
        "cym" => "wel",
        _ => &code,
    }
    .to_owned()
}
// Name selectors are UTF-8 hex tokens so spaces, commas and Unicode remain exact.
fn matches_track(t: &InfoTrack, filter: &str) -> bool {
    filter
        .split(|c: char| c == ',' || c.is_whitespace())
        .any(|f| {
            if let Some(hex) = f.strip_prefix("name:") {
                return !t.name.is_empty()
                    && hex.len() == t.name.len() * 2
                    && t.name
                        .as_bytes()
                        .iter()
                        .zip(hex.as_bytes().chunks_exact(2))
                        .all(|(byte, pair)| {
                            std::str::from_utf8(pair)
                                .ok()
                                .and_then(|s| u8::from_str_radix(s, 16).ok())
                                == Some(*byte)
                        });
            }
            !f.is_empty()
                && (f.parse::<u64>().ok() == Some(t.id)
                    || normalized_language(f) == normalized_language(&t.language))
        })
}
/// Machine-readable mkvmerge GUI progress, independent of UI language.
pub(crate) fn progress_percent(message: &str) -> Option<u8> {
    let raw = message
        .split_once("#GUI#progress ")
        .map(|(_, rest)| rest)
        .or_else(|| message.split_once("Progress:").map(|(_, rest)| rest))?;
    let n = raw.trim().split('%').next()?.trim().parse::<u8>().ok()?;
    (n <= 100).then_some(n)
}
fn compression(args: &mut Vec<String>, id: u64, value: &str) -> Result<(), String> {
    match value {
        "" | "default" => {}
        "none" | "zlib" => add(args, "--compression", format!("{id}:{value}")),
        _ => return Err("Некорректное сжатие".into()),
    };
    Ok(())
}
// One selected language applies to every track; multiple values are positional.
fn group_languages(language: &str, count: usize) -> Result<Vec<&str>, String> {
    let values: Vec<_> = language
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    match values.len() {
        0 => Ok(vec!["und"; count]),
        1 => Ok(vec![values[0]; count]),
        n if n == count => Ok(values),
        _ => Err(format!(
            "Число выбранных языков ({}) не совпадает с числом дорожек ({count})",
            values.len()
        )),
    }
}
fn track_options(
    args: &mut Vec<String>,
    id: u64,
    o: &TrackOptions,
    subtitle: bool,
) -> Result<(), String> {
    if !(-3_600_000..=3_600_000).contains(&o.delay) {
        return Err("Задержка за пределами ±3600000 мс".into());
    }
    add(
        args,
        "--language",
        format!(
            "{id}:{}",
            if o.language.is_empty() {
                "und"
            } else {
                &o.language
            }
        ),
    );
    add(args, "--track-name", format!("{id}:{}", o.name));
    flag(args, "--default-track-flag", id, o.default);
    flag(args, "--forced-display-flag", id, o.forced);
    flag(args, "--commentary-flag", id, o.commentary);
    if o.delay != 0 {
        add(args, "--sync", format!("{id}:{}", o.delay));
    }
    if subtitle {
        compression(args, id, &o.compression)?;
    }
    Ok(())
}
fn kept_tracks<'a>(r: &Request, v: &Video, info: &'a Info) -> Result<Vec<&'a InfoTrack>, String> {
    if !v.edits.is_empty() {
        let mut seen = HashSet::new();
        let mut ordered = Vec::new();
        for e in &v.edits {
            if !seen.insert(e.id) {
                return Err("Повтор ID дорожки".into());
            }
            let t = info
                .tracks
                .iter()
                .find(|t| t.id == e.id)
                .ok_or("ID дорожки изменился")?;
            if e.keep {
                ordered.push(t);
            }
        }
        ordered.extend(info.tracks.iter().filter(|t| !seen.contains(&t.id)));
        return Ok(ordered);
    }
    Ok(info
        .tracks
        .iter()
        .filter(|t| match t.kind.as_str() {
            "audio" => {
                if !r.audio_keep.trim().is_empty() {
                    matches_track(t, &r.audio_keep)
                } else {
                    !r.remove_audio
                }
            }
            "subtitles" => {
                if !r.subtitle_keep.trim().is_empty() {
                    matches_track(t, &r.subtitle_keep)
                } else {
                    !r.remove_subtitles
                }
            }
            _ => true,
        })
        .collect())
}
fn select_tracks(
    args: &mut Vec<String>,
    all: &[InfoTrack],
    kept: &[&InfoTrack],
    kind: &str,
    name: &str,
    none: &str,
) {
    let ids: Vec<_> = kept
        .iter()
        .filter(|t| t.kind == kind)
        .map(|t| t.id.to_string())
        .collect();
    if ids.len() != all.iter().filter(|t| t.kind == kind).count() {
        if ids.is_empty() {
            args.push(none.into());
        } else {
            add(args, name, ids.join(","));
        }
    }
}
fn filename(p: &str) -> String {
    Path::new(p)
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
// A restricted filename template, not arbitrary mkvmerge arguments.
fn output_name(template:&str,source:&str,index:usize,info:&Info)->Result<String,String>{
    if template.trim().is_empty(){return Ok(source.into());}
    let mut name=template.replace("%source%",source).replace("%index%",&format!("{:02}",index+1));
    if name.contains("%episode%"){
        let re=regex::Regex::new(r"(?i)(?:s\d{1,3}e|(?:^|\s)-\s*)(\d{1,4})(?:\b|_)").map_err(|e|e.to_string())?;
        let ep=re.captures(source).and_then(|c|c.get(1)).ok_or("Не удалось однозначно определить номер серии для шаблона")?;
        name=name.replace("%episode%",ep.as_str());
    }
    if name.contains("%resolution%"){
        let resolution=info.details["tracks"].as_array().into_iter().flatten().find(|t|t["type"]=="video").and_then(|t|t["properties"]["pixel_dimensions"].as_str()).ok_or("Не удалось определить разрешение для шаблона")?;
        name=name.replace("%resolution%",resolution);
    }
    if name.contains('%')||name.chars().any(|c|c.is_control()||"<>:\"/\\|?*".contains(c))||name.trim().is_empty()||name.ends_with(['.',' '])||name.len()>220{
        return Err("Недопустимый шаблон имени результата".into());
    }
    let base=name.split('.').next().unwrap_or("").to_ascii_uppercase();
    if ["CON","PRN","AUX","NUL","COM1","COM2","COM3","COM4","COM5","COM6","COM7","COM8","COM9","LPT1","LPT2","LPT3","LPT4","LPT5","LPT6","LPT7","LPT8","LPT9"].contains(&base.as_str()) {return Err("Недопустимый шаблон имени результата".into());}
    Ok(name)
}
fn job_output(r: &Request, i: usize, info: &Info) -> Result<PathBuf,String> {
    let v = &r.videos[i];
    let p = Path::new(&v.path);
    let dest = Path::new(&r.destination);
    let mut name = p
        .file_stem()
        .ok_or("Нет имени файла")?
        .to_string_lossy()
        .into_owned();
    if r.remove_crc || r.add_crc {
        let re = regex::Regex::new(r"(?i)\s*\[[0-9a-f]{8}\]").map_err(|e| e.to_string())?;
        name = re.replace_all(&name, "").into_owned();
    }
    let name=output_name(&r.filename_template,&name,i,info)?;
    let output = dest.join(format!("{name}.mkv"));
    Ok(output)
}
pub(crate) fn build_job(r: &Request, i: usize, settings: &Settings, cancel: &AtomicBool) -> Result<Job, String> {
    if cancel.load(Ordering::Relaxed) { return Err("Отменено".into()); }
    let v = &r.videos[i];
    path_file(&v.path)?;
    let info = inspect(&v.path, settings)?;
    let output = job_output(r, i, &info)?;
    let output_str = output.to_string_lossy().into_owned();
    let mut args = vec!["-o".into(), output_str.clone()];
    if r.no_date {
        args.push("--no-date".into());
    }
    match r.title_mode.as_str() {
        "" | "keep" => {}
        "remove" => add(&mut args, "--title", ""),
        "set" => add(&mut args, "--title", r.title.clone()),
        _ => return Err("Некорректный режим заголовка".into()),
    }
    if let Some(Some(ch)) = r.chapters.get(i) {
        path_file(ch)?;
        add(&mut args, "--chapters", ch.clone());
    }
    let mut seen: HashSet<String> = if r.dedup_attachments && !r.discard_attachments {
        info.attachments.iter().map(|s| s.to_lowercase()).collect()
    } else {
        HashSet::new()
    };
    for a in r
        .attachments
        .iter()
        .chain(r.per_video_attachments.get(i).into_iter().flatten())
    {
        path_file(a)?;
        if !r.dedup_attachments || seen.insert(filename(a).to_lowercase()) {
            add(&mut args, "--attach-file", a.clone());
        }
    }
    if r.discard_chapters {
        args.push("--no-chapters".into());
    }
    if r.discard_attachments {
        args.push("--no-attachments".into());
    }
    let kept = kept_tracks(r, v, &info)?;
    if !kept.iter().any(|t| t.kind == "video") {
        return Err("Не осталось видеодорожек".into());
    }
    select_tracks(
        &mut args,
        &info.tracks,
        &kept,
        "video",
        "--video-tracks",
        "--no-video",
    );
    select_tracks(
        &mut args,
        &info.tracks,
        &kept,
        "audio",
        "--audio-tracks",
        "--no-audio",
    );
    select_tracks(
        &mut args,
        &info.tracks,
        &kept,
        "subtitles",
        "--subtitle-tracks",
        "--no-subtitles",
    );
    let mut order: Vec<(String, String)> = Vec::new();
    for t in kept {
        let id = t.id;
        let e = v.edits.iter().find(|e| e.id == id);
        if let Some(e) = e {
            add(&mut args, "--language", format!("{id}:{}", e.language));
            add(&mut args, "--track-name", format!("{id}:{}", e.name));
            flag(&mut args, "--default-track-flag", id, e.default);
            flag(&mut args, "--forced-display-flag", id, e.forced);
            flag(&mut args, "--commentary-flag", id, e.commentary);
        } else {
            if t.kind == "video" {
                if let Some(value) = &r.video_name {
                    add(&mut args, "--track-name", format!("{id}:{value}"));
                }
                if let Some(value) = &r.video_language {
                    add(&mut args, "--language", format!("{id}:{value}"));
                }
            }
            let (d, f) = if t.kind == "audio" {
                (&r.audio_default, &r.audio_forced)
            } else if t.kind == "subtitles" {
                (&r.subtitle_default, &r.subtitle_forced)
            } else {
                (&r.fps, &r.fps)
            };
            if t.kind != "video" && ["audio", "subtitles"].contains(&t.kind.as_str()) {
                if !d.is_empty()
                    && info
                        .tracks
                        .iter()
                        .any(|x| x.kind == t.kind && matches_track(x, d))
                {
                    flag(&mut args, "--default-track-flag", id, matches_track(t, d));
                }
                if !f.is_empty()
                    && info
                        .tracks
                        .iter()
                        .any(|x| x.kind == t.kind && matches_track(x, f))
                {
                    flag(&mut args, "--forced-display-flag", id, matches_track(t, f));
                }
            }
        }
        if t.kind == "video" && !r.fps.trim().is_empty() {
            let duration = fps_duration(&r.fps)?;
            add(&mut args, "--default-duration", format!("{id}:{duration}"));
        }
        if t.kind == "subtitles" {
            compression(&mut args, id, &r.source_compression)?;
        }
        order.push((t.kind.clone(), format!("0:{id}")));
    }
    // MKVmerge options apply to the following input; preserve explicit source order.
    args.push(v.path.clone());
    let mut file_id = 1;
    let mut inserted: HashMap<(String, usize), usize> = HashMap::new();
    for g in &r.groups {
        if !["audio", "subtitles"].contains(&g.kind.as_str()) {
            return Err("Некорректный тип внешней дорожки".into());
        }
        let Some(Some(file)) = g.files.get(i) else {
            continue;
        };
        if cancel.load(Ordering::Relaxed) { return Err("Отменено".into()); }
        let ext_info = inspect(file, settings)?;
        let tracks: Vec<_> = ext_info
            .tracks
            .iter()
            .filter(|t| t.kind == g.kind)
            .collect();
        if tracks.is_empty() {
            return Err(format!("Нет нужных дорожек: {file}"));
        }
        let o = g
            .overrides
            .get(i)
            .and_then(Option::as_ref)
            .unwrap_or(&g.options);
        args.extend(
            [
                "--no-video",
                "--no-chapters",
                "--no-attachments",
                "--no-buttons",
                "--no-global-tags",
                "--no-track-tags",
            ]
            .map(str::to_owned),
        );
        if g.kind == "audio" {
            args.push("--no-subtitles".into());
        } else {
            args.push("--no-audio".into());
        }
        let count = inserted.entry((g.kind.clone(), o.position)).or_default();
        let assigned_languages =
            group_languages(&o.language, tracks.len()).map_err(|e| format!("{file}: {e}"))?;
        for (t, language) in tracks.into_iter().zip(assigned_languages) {
            let mut options = o.clone();
            options.language = language.to_owned();
            track_options(&mut args, t.id, &options, g.kind == "subtitles")?;
            let positions: Vec<_> = order
                .iter()
                .enumerate()
                .filter(|(_, x)| x.0 == g.kind)
                .map(|(i, _)| i)
                .collect();
            // position 0 = append after tracks of the same type, or before subtitles for audio.
            let pos = if o.position == 0 {
                positions.last().map(|n| n + 1).unwrap_or_else(|| {
                    if g.kind == "audio" {
                        order
                            .iter()
                            .position(|x| x.0 == "subtitles")
                            .unwrap_or(order.len())
                    } else {
                        order.len()
                    }
                })
            } else {
                positions
                    .get(o.position - 1 + *count)
                    .copied()
                    .unwrap_or_else(|| {
                        positions.last().map(|n| n + 1).unwrap_or_else(|| {
                            if g.kind == "audio" {
                                order
                                    .iter()
                                    .position(|x| x.0 == "subtitles")
                                    .unwrap_or(order.len())
                            } else {
                                order.len()
                            }
                        })
                    })
            };
            order.insert(pos, (g.kind.clone(), format!("{file_id}:{}", t.id)));
            *count += 1;
        }
        args.push(file.clone());
        file_id += 1;
    }
    let audio_count = order.iter().filter(|(kind, _)| kind == "audio").count();
    add(
        &mut args,
        "--track-order",
        order
            .into_iter()
            .map(|(_, id)| id)
            .collect::<Vec<_>>()
            .join(","),
    );
    let warning = if audio_count==0 && r.require_audio.unwrap_or(true) {Some("Нет аудиодорожек в результате".into())} else {output.exists().then(|| "Результат уже существует".into())};
    Ok(Job {
        input: v.path.clone(),
        output: output_str,
        args,
        warning,
        input_size: fs::metadata(&v.path).map_err(|e| e.to_string())?.len(),
        audio_count,
    })
}
pub(crate) fn validate_request(r: &Request) -> Result<(), String> {
    if r.videos.is_empty() {
        return Err("Добавьте видео".into());
    }
    let dest = Path::new(&r.destination);
    if !dest.is_absolute() || !dest.is_dir() {
        return Err("Выберите существующую выходную папку (оригиналы не перезаписываются)".into());
    }
    if r.videos.len() > 5000 || r.groups.len() > 100 {
        return Err("Слишком большая очередь".into());
    }
    Ok(())
}
/// Fast queue preview. Actual track validation and command construction happen per job at start.
pub(crate) fn preview(r: &Request, source_info: &HashMap<String, Info>) -> Result<Vec<Job>, String> {
    validate_request(r)?;
    let unknown = Info { tracks: vec![], attachments: vec![], details: serde_json::json!({"tracks":[{"type":"video","properties":{"pixel_dimensions":"resolution"}}]}) };
    let mut seen = HashSet::new();
    let mut jobs = Vec::with_capacity(r.videos.len());
    for (i,v) in r.videos.iter().enumerate() {
        let info = source_info.get(&v.path).filter(|x| x.details["tracks"].as_array().is_some_and(|ts| ts.iter().any(|t| t["type"]=="video" && t["properties"]["pixel_dimensions"].is_string())));
        let pending_resolution = r.filename_template.contains("%resolution%") && info.is_none();
        let output = job_output(r,i,info.unwrap_or(&unknown))?;
        let key = output.to_string_lossy().to_lowercase();
        if !pending_resolution && !seen.insert(key) { return Err(format!("Коллизия выходных имён: {}",output.display())); }
        let audio_count = r.groups.iter().filter(|g| g.kind=="audio" && g.files.get(i).is_some_and(Option::is_some)).count();
        let warning = if !pending_resolution && output.exists() { Some("Результат уже существует".into()) } else { None };
        jobs.push(Job { input: v.path.clone(), output: output.to_string_lossy().into_owned(), args: vec![], warning, input_size: fs::metadata(&v.path).map_err(|e| e.to_string())?.len(), audio_count });
    }
    Ok(jobs)
}
#[cfg(test)]
fn plan(r: &Request, s: &Settings) -> Result<Vec<Job>, String> {
    validate_request(r)?;
    let mut jobs = Vec::new();
    let mut seen = HashSet::new();
    for i in 0..r.videos.len() {
        let j = build_job(r, i, s, &AtomicBool::new(false))?;
        let key = j.output.to_lowercase();
        if !seen.insert(key) {
            return Err(format!("Коллизия выходных имён: {}", j.output));
        }
        jobs.push(j);
    }
    Ok(jobs)
}
fn crc32(path: &Path, cancel: &AtomicBool) -> Result<u32, String> {
    let mut table = [0u32; 256];
    for (i, item) in table.iter_mut().enumerate() {
        let mut c = u32::try_from(i).map_err(|e| e.to_string())?;
        for _ in 0..8 {
            c = if c & 1 == 1 {
                (c >> 1) ^ 0xEDB8_8320
            } else {
                c >> 1
            };
        }
        *item = c;
    }
    let mut f = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut buf = [0u8; 65536];
    let mut crc = 0xFFFF_FFFF;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Отменено".into());
        }
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        for b in &buf[..n] {
            crc = table[usize::from((crc ^ u32::from(*b)).to_le_bytes()[0])] ^ (crc >> 8);
        }
    }
    Ok(!crc)
}
pub(crate) fn run(
    job: &Job,
    r: &Request,
    s: &Settings,
    cancel: &AtomicBool,
    log: &Log,
    finalizing: impl FnOnce(),
) -> Result<String, String> {
    if job.warning.is_some() || Path::new(&job.output).exists() {
        return Err(job.warning.clone().unwrap_or_else(||"Результат уже существует".into()));
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("Отменено".into());
    }
    let output = Path::new(&job.output);
    let dir = tempfile::Builder::new()
        .prefix(".dub-mux-")
        .tempdir_in(output.parent().ok_or("Нет выходной папки")?)
        .map_err(|e| e.to_string())?;
    let temp = dir.path().join("result.mkv");
    let mut args = job.args.clone();
    args[1] = temp.to_string_lossy().into_owned();
    let json = dir.path().join("options.json");
    fs::write(
        &json,
        serde_json::to_vec_pretty(&args).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let mut command = engine::cmd(&s.tools.mkvmerge, dir.path())?;
    command
        .arg("--gui-mode")
        .arg(format!("@{}", json.display()));
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    let readers = engine::collect(&mut child, "mkvmerge", log);
    let result = loop {
        if cancel.load(Ordering::Relaxed) {
            engine::kill(&mut child);
            break Err("Отменено".into());
        }
        match child.try_wait() {
            Ok(Some(st)) => {
                break match st.code() {
                    Some(0) => Ok(()),
                    Some(1) => {
                        log("mkvmerge: завершено с предупреждениями".into(), false);
                        Ok(())
                    }
                    _ => Err(format!("mkvmerge: {st}")),
                }
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => {
                engine::kill(&mut child);
                break Err(e.to_string());
            }
        }
    };
    for t in readers {
        let _ = t.join();
    }
    result?;
    if cancel.load(Ordering::Relaxed) {
        return Err("Отменено".into());
    }
    finalizing();
    let final_path = if r.add_crc {
        let name = output.file_stem().ok_or("Нет имени")?.to_string_lossy();
        output.with_file_name(format!("{name} [{:08X}].mkv", crc32(&temp, cancel)?))
    } else {
        output.to_path_buf()
    };
    engine::publish(&temp, &final_path)?;
    Ok(final_path.to_string_lossy().into_owned())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lightweight_preview_does_not_read_media_or_launch_tools() {
        let d = tempfile::tempdir().unwrap();
        let source = d.path().join("source");
        let dest = d.path().join("destination");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&dest).unwrap();
        let videos: Vec<Video> = (0..51).map(|i| {
            let path = source.join(format!("episode-{i:02}.mkv"));
            fs::write(&path, b"not a media file").unwrap();
            Video { path: path.to_string_lossy().into_owned(), edits: vec![] }
        }).collect();
        let groups = (0..6).map(|i| Group {
            kind: (if i<4 {"audio"} else {"subtitles"}).into(),
            files: (0..51).map(|_| Some("not-probed".into())).collect(),
            ..Group::default()
        }).collect();
        let request = Request { videos, groups, destination: dest.to_string_lossy().into_owned(), ..Request::default() };
        let jobs = preview(&request, &HashMap::new()).unwrap();
        assert_eq!(jobs.len(), 51);
        assert!(jobs.iter().all(|j| j.args.is_empty() && j.audio_count==4 && j.warning.is_none()));
        fs::write(&jobs[0].output,b"existing").unwrap();
        let jobs = preview(&request,&HashMap::new()).unwrap();
        assert!(jobs[0].warning.is_some());
        assert_eq!(fs::read(&jobs[0].output).unwrap().as_slice(), b"existing");
    }
    #[test]
    fn filename_template_validates_and_expands(){
        let info=Info{tracks:vec![],attachments:vec![],details:serde_json::json!({"tracks":[{"type":"video","properties":{"pixel_dimensions":"1920x1080"}}]})};
        assert_eq!(output_name("%source% - %episode% [%resolution%]","Demo - 03",2,&info).unwrap(),"Demo - 03 - 03 [1920x1080]");
        assert_eq!(output_name("%index%","Demo",2,&info).unwrap(),"03");
        for bad in ["../other","%unknown%","CON","%episode%"]{assert!(output_name(bad,"Demo",0,&info).is_err());}
    }
    #[test]
    fn progress_protocol() {
        assert_eq!(progress_percent("[mkvmerge] #GUI#progress 37%"), Some(37));
        assert_eq!(progress_percent("[mkvmerge] Progress: 89%"), Some(89));
        assert_eq!(progress_percent("#GUI#progress 101%"), None);
        assert_eq!(progress_percent("Error: 20%"), None);
    }
    #[test]
    fn fps_progressive_interlaced_and_fraction() {
        for (input, output) in [
            ("24", "24fps"),
            ("24p", "24p"),
            ("50i", "50i"),
            ("24000/1001p", "24000/1001p"),
            ("23.976", "23.976fps"),
        ] {
            assert_eq!(fps_duration(input).as_deref(), Ok(output));
        }
        for bad in ["0", "241p", "24P", "24/0p", "NaN", "24p;foo", "1e2"] {
            assert!(fps_duration(bad).is_err());
        }
    }
    #[test]
    fn group_languages_follow_track_order() {
        assert_eq!(group_languages("rus,eng", 2).unwrap(), ["rus", "eng"]);
        assert_eq!(group_languages("rus", 2).unwrap(), ["rus", "rus"]);
        assert_eq!(group_languages("", 1).unwrap(), ["und"]);
        assert!(group_languages("rus,eng", 1).is_err());
    }
    #[test]
    fn natural_order() {
        let mut files = ["episode10.mkv", "episode2.mkv", "episode01.mkv"];
        files.sort_by_cached_key(|x| natural_key(x));
        assert_eq!(files, ["episode01.mkv", "episode2.mkv", "episode10.mkv"]);
    }
    #[test]
    fn flags_and_sync() {
        let mut args = Vec::new();
        let o = TrackOptions {
            language: "rus".into(),
            name: "Dub".into(),
            default: true,
            forced: true,
            commentary: true,
            delay: -120,
            compression: "none".into(),
            position: 1,
        };
        track_options(&mut args, 3, &o, true).unwrap();
        assert!(args.windows(2).any(|x| x == ["--sync", "3:-120"]));
        assert!(args.windows(2).any(|x| x == ["--commentary-flag", "3:1"]));
        assert!(args.windows(2).any(|x| x == ["--compression", "3:none"]));
    }
    #[test]
    fn crc_known() {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        fs::write(tmp.path(), b"123456789").unwrap();
        assert_eq!(
            crc32(tmp.path(), &AtomicBool::new(false)).unwrap(),
            0xcbf43926
        );
    }
    #[test]
    fn source_filter_and_multiple_flags() {
        let t = |id, kind: &str, language: &str| InfoTrack {
            id,
            kind: kind.into(),
            language: language.into(),
            codec: "".into(),
            name: "".into(),
            default: false,
            forced: false,
            commentary: false,
        };
        let info = Info {
            tracks: vec![
                t(0, "video", "jpn"),
                t(1, "audio", "rus"),
                t(2, "audio", "eng"),
                t(3, "subtitles", "rus"),
            ],
            attachments: vec![],
            details: serde_json::Value::Null,
        };
        let r = Request {
            audio_keep: "rus,2".into(),
            remove_subtitles: true,
            ..Default::default()
        };
        let ids = kept_tracks(&r, &Video::default(), &info)
            .unwrap()
            .iter()
            .map(|t| t.id)
            .collect::<Vec<_>>();
        assert_eq!(ids, [0, 1, 2]);
        let mut named = t(9, "audio", "rus");
        named.name = "Студия, A".into();
        let token = format!(
            "name:{}",
            named
                .name
                .as_bytes()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
        assert!(matches_track(&named, &token));
        assert!(!matches_track(&named, "name:abcd"));
        assert!(matches_track(&t(5, "audio", "ger"), "deu"));
        assert!(matches_track(&t(6, "subtitles", "fre"), "fra"));
    }
    #[test]
    #[ignore = "requires installed FFmpeg and MKVToolNix"]
    fn mux_real_smoke() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path();
        let video = dir.join("01 movie !.mkv");
        let audio = dir.join("dub !.wav");
        let audio2 = dir.join("other.wav");
        let subtitles = dir.join("subs.srt");
        let chapters = dir.join("chapters.xml");
        let attachment = dir.join("readme.txt");
        let dest = dir.join("out");
        fs::create_dir(&dest).unwrap();
        let ff = std::env::var("DUB_TEST_FFMPEG").expect("FFmpeg path");
        let mkv = std::env::var("DUB_TEST_MKVMERGE").expect("mkvmerge path");
        let status = std::process::Command::new(&ff)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "color=c=black:s=64x64:r=24",
                "-f",
                "lavfi",
                "-i",
                "anullsrc=r=48000:cl=stereo",
                "-t",
                "1",
                "-c:v",
                "mpeg4",
                "-c:a",
                "aac",
            ])
            .arg(&video)
            .status()
            .unwrap();
        assert!(status.success());
        let status = std::process::Command::new(&ff)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "anullsrc=r=48000:cl=mono",
                "-t",
                "1",
                "-c:a",
                "pcm_s16le",
            ])
            .arg(&audio)
            .status()
            .unwrap();
        assert!(status.success());
        fs::copy(&audio, &audio2).unwrap();
        fs::write(&subtitles, "1\n00:00:00,000 --> 00:00:00,900\nTest\n").unwrap();
        fs::write(&chapters,r#"<?xml version="1.0" encoding="UTF-8"?><Chapters><EditionEntry><ChapterAtom><ChapterTimeStart>00:00:00.000</ChapterTimeStart><ChapterDisplay><ChapterString>Start</ChapterString><ChapterLanguage>eng</ChapterLanguage></ChapterDisplay></ChapterAtom></EditionEntry></Chapters>"#).unwrap();
        fs::write(&attachment, "attachment").unwrap();
        let path = |p: &Path| p.to_string_lossy().into_owned();
        let opts = TrackOptions {
            language: "rus".into(),
            name: "Dub".into(),
            default: true,
            forced: true,
            commentary: true,
            delay: -50,
            compression: "none".into(),
            position: 1,
        };
        let groups = vec![
            Group {
                kind: "audio".into(),
                files: vec![Some(path(&audio))],
                options: opts.clone(),
                overrides: vec![],
            },
            Group {
                kind: "audio".into(),
                files: vec![Some(path(&audio2))],
                options: opts.clone(),
                overrides: vec![],
            },
            Group {
                kind: "subtitles".into(),
                files: vec![Some(path(&subtitles))],
                options: opts,
                overrides: vec![],
            },
        ];
        let r = Request {
            videos: vec![Video {
                path: path(&video),
                edits: vec![],
            }],
            groups,
            chapters: vec![Some(path(&chapters))],
            attachments: vec![path(&attachment)],
            destination: path(&dest),
            remove_audio: true,
            discard_chapters: true,
            dedup_attachments: true,
            no_date: true,
            title_mode: "set".into(),
            title: "Test title".into(),
            fps: "24000/1001p".into(),
            source_compression: "none".into(),
            add_crc: true,
            ..Default::default()
        };
        let mut s = Settings::default();
        s.tools.mkvmerge = mkv;
        s.tools.ffmpeg = ff;
        let jobs = plan(&r, &s).unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].audio_count, 2);
        assert!(jobs[0].input_size > 0);
        assert!(jobs[0]
            .args
            .windows(2)
            .any(|a| a == ["--default-duration", "0:24000/1001p"]));
        let progress = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let captured = std::sync::Arc::clone(&progress);
        let logger: Log = std::sync::Arc::new(move |msg, _| {
            eprintln!("{msg}");
            if let Some(percent) = progress_percent(&msg) {
                captured.lock().unwrap().push(percent);
            }
        });
        let before = fs::read(&video).unwrap();
        let result = run(&jobs[0], &r, &s, &AtomicBool::new(false), &logger, || {}).unwrap();
        assert!(
            progress.lock().unwrap().contains(&100),
            "missing GUI progress"
        );
        assert_eq!(fs::read(&video).unwrap(), before);
        assert_eq!(fs::read(&audio).unwrap(), fs::read(&audio2).unwrap());
        let info = inspect(&result, &s).unwrap();
        assert_eq!(info.tracks.iter().filter(|t| t.kind == "audio").count(), 2);
        assert_eq!(
            info.tracks
                .iter()
                .filter(|t| t.kind == "audio" && t.default && t.forced && t.commentary)
                .count(),
            2
        );
        assert_eq!(
            info.tracks.iter().filter(|t| t.kind == "subtitles").count(),
            1
        );
        assert_eq!(info.attachments.len(), 1);
        assert_eq!(
            info.details["container"]["properties"]["title"],
            "Test title"
        );
        assert!(info.details["chapters"]
            .as_array()
            .is_some_and(|x| !x.is_empty()));
        assert!(video.exists());
        assert!(Path::new(&result).is_file());
        assert!(result.contains('['));
    }
}
