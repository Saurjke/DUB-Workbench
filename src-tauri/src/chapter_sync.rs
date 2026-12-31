//! Shift Matroska XML chapter timestamps without reserializing the document.
use quick_xml::{events::Event, Reader};
use serde::Serialize;
use std::{fs, io::Write, path::Path};

#[derive(Debug, Serialize)]
pub(crate) struct ShiftResult {
    output: String,
    events: usize,
    clipped: usize,
}

const INVALID: &str = "Некорректный XML глав Matroska или таймкод";
const SECOND: i64 = 1_000_000_000;

fn parse_time(s: &str) -> Result<i64, String> {
    let (main, fraction) = s.split_once('.').ok_or(INVALID)?;
    let fields: Vec<_> = main.split(':').collect();
    if fields.len() != 3 || fraction.is_empty() || fraction.len() > 9
        || fields.iter().any(|f| f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()))
        || !fraction.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(INVALID.into());
    }
    let h = fields[0].parse::<i64>().map_err(|_| INVALID)?;
    let m = fields[1].parse::<i64>().map_err(|_| INVALID)?;
    let sec = fields[2].parse::<i64>().map_err(|_| INVALID)?;
    if h > 9999 || m >= 60 || sec >= 60 {
        return Err(INVALID.into());
    }
    let ns = fraction.parse::<i64>().map_err(|_| INVALID)?
        * 10_i64.pow(9 - fraction.len() as u32);
    Ok((h * 3600 + m * 60 + sec) * SECOND + ns)
}

fn time_string(ns: i64) -> String {
    let s = ns / SECOND;
    format!("{:02}:{:02}:{:02}.{:09}", s / 3600, s / 60 % 60, s % 60, ns % SECOND)
}

#[derive(Default)]
struct Atom {
    start: Option<i64>,
    end: Option<i64>,
}

// The parser only identifies the exact ranges to replace. Comments, DTD,
// nested editions, whitespace, UID, names, flags and XML declaration remain
// byte-for-byte unchanged. No entity resolution or external document loading.
fn shift_xml(text: &str, delay: i64, stats: &mut ShiftResult) -> Result<String, String> {
    let mut reader = Reader::from_str(text);
    let mut stack: Vec<String> = Vec::new();
    let mut atoms: Vec<Atom> = Vec::new();
    let mut root_seen = false;
    let mut time_start = None;
    let mut output = String::with_capacity(text.len());
    let mut copied = 0;
    loop {
        let before = reader.buffer_position() as usize;
        let event = reader.read_event().map_err(|_| INVALID)?;
        let after = reader.buffer_position() as usize;
        // A timestamp must be plain character data, not markup or entities.
        if time_start.is_some() && !matches!(&event, Event::Text(_) | Event::End(_)) {
            return Err(INVALID.into());
        }
        match event {
            Event::Start(tag) => {
                let name = tag.name().as_ref().to_owned();
                if stack.is_empty() {
                    if root_seen || name.as_str() != "Chapters" {
                        return Err(INVALID.into());
                    }
                    root_seen = true;
                }
                if name.as_str() == "ChapterAtom" {
                    let parent = stack.last().map(String::as_str);
                    if parent != Some("EditionEntry") && parent != Some("ChapterAtom") {
                        return Err(INVALID.into());
                    }
                    atoms.push(Atom::default());
                } else if name.as_str() == "ChapterTimeStart" || name.as_str() == "ChapterTimeEnd" {
                    if stack.last().map(String::as_str) != Some("ChapterAtom") {
                        return Err(INVALID.into());
                    }
                    time_start = Some(after);
                }
                stack.push(name);
            }
            Event::End(tag) => {
                let name = tag.name();
                let name = name.as_ref();
                if stack.pop().as_deref() != Some(name) {
                    return Err(INVALID.into());
                }
                if name == "ChapterTimeStart" || name == "ChapterTimeEnd" {
                    let start = time_start.take().ok_or(INVALID)?;
                    let raw = text.get(start..before).ok_or(INVALID)?;
                    let trimmed = raw.trim();
                    let value = parse_time(trimmed)?;
                    let atom = atoms.last_mut().ok_or(INVALID)?;
                    let slot = if name == "ChapterTimeStart" { &mut atom.start } else { &mut atom.end };
                    if slot.replace(value).is_some() {
                        return Err(INVALID.into());
                    }
                    let shifted = value + delay * 1_000_000;
                    if shifted < 0 {
                        stats.clipped += 1;
                    }
                    if delay != 0 {
                        let leading = raw.len() - raw.trim_start().len();
                        let trailing = raw.len() - raw.trim_end().len();
                        output.push_str(&text[copied..start + leading]);
                        output.push_str(&time_string(shifted.max(0)));
                        copied = before - trailing;
                    }
                } else if name == "ChapterAtom" {
                    let atom = atoms.pop().ok_or(INVALID)?;
                    let start = atom.start.ok_or(INVALID)?;
                    if atom.end.is_some_and(|end| end < start) {
                        return Err(INVALID.into());
                    }
                    stats.events += 1;
                }
            }
            Event::Empty(tag) => {
                if stack.is_empty()
                    || matches!(tag.name().as_ref(), "ChapterAtom" | "ChapterTimeStart" | "ChapterTimeEnd")
                {
                    return Err(INVALID.into());
                }
            }
            Event::Text(_) if stack.is_empty() => {
                if !text.get(before..after).ok_or(INVALID)?.trim().is_empty() {
                    return Err(INVALID.into());
                }
            }
            Event::Decl(decl) => {
                if let Some(encoding) = decl.encoding() {
                    let encoding = encoding.map_err(|_| INVALID)?;
                    if !encoding.as_ref().eq_ignore_ascii_case("utf-8") {
                        return Err("XML глав: используйте UTF-8".into());
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !root_seen || !stack.is_empty() || !atoms.is_empty() || stats.events == 0 {
        return Err(INVALID.into());
    }
    output.push_str(&text[copied..]);
    Ok(output)
}

pub(crate) fn shift(path: &str, delay: i64) -> Result<ShiftResult, String> {
    if !(-3_600_000..=3_600_000).contains(&delay) {
        return Err("Задержка должна быть от -3600000 до 3600000 мс".into());
    }
    let p = Path::new(path);
    if !p.is_absolute() || !p.is_file() {
        return Err("Файл глав не найден".into());
    }
    let ext = p.extension().and_then(|v| v.to_str()).unwrap_or_default();
    if !ext.eq_ignore_ascii_case("xml") {
        return Err("Поддерживаются главы Matroska XML".into());
    }
    let bytes = fs::read(p).map_err(|e| e.to_string())?;
    let (bom, body) = if bytes.starts_with(&[0xef, 0xbb, 0xbf]) {
        bytes.split_at(3)
    } else {
        bytes.split_at(0)
    };
    let text = std::str::from_utf8(body).map_err(|_| "XML глав: используйте UTF-8")?;
    if text.contains('\0') {
        return Err("XML глав: используйте UTF-8".into());
    }
    let mut stats = ShiftResult { output: String::new(), events: 0, clipped: 0 };
    let shifted = shift_xml(text, delay, &mut stats)?;
    let destination = p.parent().and_then(Path::parent)
        .ok_or("Нет родительской папки для результата глав")?;
    let stem = p.file_stem().ok_or("Некорректное имя файла глав")?.to_string_lossy();
    let out = destination.join(format!("{stem}-new.{ext}"));
    if out.exists() {
        return Err("Файл результата уже существует".into());
    }
    crate::sync_output::write_visible(&out, |file| {
        file.write_all(bom)?;
        file.write_all(shifted.as_bytes())
    })?;
    stats.output = out.to_string_lossy().into_owned();
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    const XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<!-- <!DOCTYPE Chapters SYSTEM \"matroskachapters.dtd\"> -->\r\n<Chapters><EditionEntry><EditionUID>123</EditionUID><ChapterAtom><ChapterUID>42</ChapterUID><ChapterTimeStart>00:00:02.753000123</ChapterTimeStart><ChapterTimeEnd>00:00:10.000000000</ChapterTimeEnd><ChapterDisplay><ChapterString>Имя &amp; text</ChapterString></ChapterDisplay><ChapterAtom><ChapterTimeStart>00:00:00.500</ChapterTimeStart><ChapterTimeEnd>00:00:01.100</ChapterTimeEnd></ChapterAtom></ChapterAtom></EditionEntry></Chapters>";
    #[test]
    fn shift_all_times_preserves_metadata_bom_and_source() {
        let d = tempfile::tempdir().unwrap();
        let source = d.path().join("Главы");
        fs::create_dir(&source).unwrap();
        let p = source.join("01.XML");
        let text = format!("\u{feff}{XML}");
        fs::write(&p, &text).unwrap();
        let result = shift(p.to_str().unwrap(), -990).unwrap();
        assert_eq!((result.events, result.clipped), (2, 1));
        assert_eq!(Path::new(&result.output), d.path().join("01-new.XML"));
        let expected = text.replace("00:00:02.753000123", "00:00:01.763000123")
            .replace("00:00:10.000000000", "00:00:09.010000000")
            .replace("00:00:00.500", "00:00:00.000000000")
            .replace("00:00:01.100", "00:00:00.110000000");
        assert_eq!(fs::read_to_string(&result.output).unwrap(), expected);
        assert_eq!(fs::read_to_string(&p).unwrap(), text);
        assert!(shift(p.to_str().unwrap(), 990).is_err());
    }
    #[test]
    fn zero_is_exact_and_positive_preserves_nanoseconds() {
        let mut stats = ShiftResult { output: String::new(), events: 0, clipped: 0 };
        assert_eq!(shift_xml(XML, 0, &mut stats).unwrap(), XML);
        assert_eq!(stats.events, 2);
        let shifted = shift_xml(XML, 990, &mut stats).unwrap();
        assert!(shifted.contains("00:00:03.743000123"));
        assert!(shifted.contains("00:00:01.490000000"));
    }
    #[test]
    fn malformed_or_non_chapter_xml_is_rejected() {
        for xml in ["<Other/>", "<Chapters><EditionEntry><ChapterAtom/></EditionEntry></Chapters>",
            "<Chapters><EditionEntry><ChapterAtom><ChapterTimeStart>bad</ChapterTimeStart></ChapterAtom></EditionEntry></Chapters>",
            "<Chapters><EditionEntry><ChapterAtom><ChapterTimeStart>00:00:01.000</ChapterTimeStart></ChapterAtom></EditionEntry>",
            "<Chapters><EditionEntry><ChapterAtom><ChapterTimeStart>00:00:03.000</ChapterTimeStart><ChapterTimeEnd>00:00:02.000</ChapterTimeEnd></ChapterAtom></EditionEntry></Chapters>"] {
            let mut stats = ShiftResult { output: String::new(), events: 0, clipped: 0 };
            assert!(shift_xml(xml, 100, &mut stats).is_err(), "{xml}");
        }
    }
}
