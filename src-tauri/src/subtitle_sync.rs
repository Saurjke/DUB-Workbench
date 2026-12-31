use serde::Serialize;
use std::{fs, io::Write, path::Path};

#[derive(Debug, Serialize)]
pub(crate) struct ShiftResult {
    output: String,
    events: usize,
    clipped: usize,
    removed: usize,
}
fn format_error() -> String {
    "Некорректный тайминг или формат события субтитров".into()
}
fn parse_time(s: &str, ass: bool) -> Result<i64, String> {
    let (main, fraction) = s
        .trim()
        .rsplit_once(if ass { '.' } else { ',' })
        .ok_or_else(format_error)?;
    let fields: Vec<_> = main.split(':').collect();
    if fields.len() != 3
        || fraction.len() != if ass { 2 } else { 3 }
        || !fraction.bytes().all(|c| c.is_ascii_digit())
    {
        return Err(format_error());
    }
    let vals: Vec<i64> = fields
        .iter()
        .map(|v| {
            if v.is_empty() || !v.bytes().all(|c| c.is_ascii_digit()) {
                return Err(format_error());
            }
            v.parse::<i64>().map_err(|_| format_error())
        })
        .collect::<Result<_, _>>()?;
    if vals[0] > 9999 || vals[1] >= 60 || vals[2] >= 60 {
        return Err(format_error());
    }
    Ok((vals[0] * 3600 + vals[1] * 60 + vals[2]) * 1000
        + fraction.parse::<i64>().map_err(|_| format_error())? * if ass { 10 } else { 1 })
}
fn time_string(n: i64, ass: bool) -> String {
    let (h, m, s) = (n / 3_600_000, n / 60_000 % 60, n / 1000 % 60);
    if ass {
        format!("{h}:{m:02}:{s:02}.{:02}", n / 10 % 100)
    } else {
        format!("{h:02}:{m:02}:{s:02},{:03}", n % 1000)
    }
}
fn bounds(
    start: &str,
    end: &str,
    delay: i64,
    ass: bool,
    stats: &mut ShiftResult,
) -> Result<Option<(i64, i64)>, String> {
    let a = parse_time(start, ass)?;
    let b = parse_time(end, ass)?;
    if b < a {
        return Err(format_error());
    }
    stats.events += 1;
    let (a, b) = (a + delay, b + delay);
    if b <= 0 && delay < 0 {
        stats.removed += 1;
        return Ok(None);
    }
    if a < 0 {
        stats.clipped += 1;
    }
    Ok(Some((a.max(0), b.max(0))))
}
fn replace_time(s: &str, n: i64, ass: bool) -> String {
    let leading = s.len() - s.trim_start().len();
    let trailing = s.trim_end().len();
    format!("{}{}{}", &s[..leading], time_string(n, ass), &s[trailing..])
}
fn shift_ass(text: &str, delay: i64, stats: &mut ShiftResult) -> Result<String, String> {
    let delay = ((delay as f64 / 10.0).round() as i64) * 10;
    let mut output = String::new();
    let mut events = false;
    let mut format = None;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);
        let ending = &line[body.len()..];
        if body.trim_start().starts_with('[') {
            events = body.trim().eq_ignore_ascii_case("[Events]");
        }
        if events {
            if let Some((kind, contents)) = body.split_once(':') {
                if kind.trim().eq_ignore_ascii_case("Format") {
                    let names: Vec<_> = contents
                        .split(',')
                        .map(|s| s.trim().to_ascii_lowercase())
                        .collect();
                    let a = names.iter().position(|v| v == "start");
                    let b = names.iter().position(|v| v == "end");
                    format = a
                        .zip(b)
                        .filter(|(a, b)| *a < names.len() - 1 && *b < names.len() - 1)
                        .map(|(a, b)| (a, b, names.len()));
                } else if [
                    "Dialogue", "Comment", "Picture", "Sound", "Movie", "Command",
                ]
                .iter()
                .any(|k| kind.trim().eq_ignore_ascii_case(k))
                {
                    let (a, b, count) = format.ok_or_else(format_error)?;
                    let mut fields: Vec<String> =
                        contents.splitn(count, ',').map(str::to_owned).collect();
                    if fields.len() != count {
                        return Err(format_error());
                    }
                    if let Some((start, end)) = bounds(&fields[a], &fields[b], delay, true, stats)?
                    {
                        fields[a] = replace_time(&fields[a], start, true);
                        fields[b] = replace_time(&fields[b], end, true);
                        output.push_str(kind);
                        output.push(':');
                        output.push_str(&fields.join(","));
                        output.push_str(ending);
                    }
                    continue;
                }
            }
        }
        output.push_str(line);
    }
    Ok(output)
}
fn shift_srt(text: &str, delay: i64, stats: &mut ShiftResult) -> Result<String, String> {
    // Process blocks rather than replacing arbitrary timestamp-like dialogue text.
    let separators = regex::Regex::new(r"\r?\n[ \t]*\r?\n").expect("static regex");
    let timing=regex::Regex::new(r"^([ \t]*)([0-9]+:[0-9]{2}:[0-9]{2},[0-9]{3})([ \t]+-->[ \t]+)([0-9]+:[0-9]{2}:[0-9]{2},[0-9]{3})([^\r\n]*)").expect("static regex");
    let mut result = String::new();
    let mut start = 0;
    for sep in separators
        .find_iter(text)
        .map(Some)
        .chain(std::iter::once(None))
    {
        let end = sep.as_ref().map_or(text.len(), |m| m.start());
        let block = &text[start..end];
        let mut lines = block.split_inclusive('\n');
        let mut offset = 0;
        let mut found = false;
        let mut keep = true;
        let mut new = String::new();
        for line in lines.by_ref().take(2) {
            if let Some(c) = timing.captures(line) {
                found = true;
                match bounds(&c[2], &c[4], delay, false, stats)? {
                    Some((a, b)) => {
                        new.push_str(&block[..offset]);
                        new.push_str(&format!(
                            "{}{}{}{}{}",
                            &c[1],
                            time_string(a, false),
                            &c[3],
                            time_string(b, false),
                            &c[5]
                        ));
                        new.push_str(&line[c.get(0).expect("capture").end()..]);
                        new.push_str(&block[offset + line.len()..]);
                    }
                    None => keep = false,
                }
                break;
            }
            offset += line.len();
        }
        if !found && !block.trim().is_empty() {
            return Err(format_error());
        }
        if keep {
            result.push_str(if found { &new } else { block });
            if let Some(ref m) = sep {
                result.push_str(m.as_str());
            }
        }
        start = sep.map_or(text.len(), |m| m.end());
    }
    Ok(result)
}
pub(crate) fn shift(path: &str, delay: i64) -> Result<ShiftResult, String> {
    if !(-3_600_000..=3_600_000).contains(&delay) {
        return Err("Задержка должна быть от -3600000 до 3600000 мс".into());
    }
    let p = Path::new(path);
    if !p.is_absolute() || !p.is_file() {
        return Err("Файл субтитров не найден".into());
    }
    let ext = p
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !["ass", "ssa", "srt"].contains(&ext.as_str()) {
        return Err("Поддерживаются форматы ASS, SSA, SRT".into());
    }
    let data = fs::read(p).map_err(|e| e.to_string())?;
    // Map bytes one-to-one so UTF-8/ANSI/Windows-1251 payloads are not transcoded.
    if data.starts_with(&[0xff, 0xfe]) || data.starts_with(&[0xfe, 0xff]) || data.contains(&0) {
        return Err("UTF-16 или двоичные субтитры: сначала сохраните как UTF-8".into());
    }
    let (bom, body) = if data.starts_with(&[0xef, 0xbb, 0xbf]) {
        (&data[..3], &data[3..])
    } else {
        (&data[..0], data.as_slice())
    };
    let text: String = body.iter().map(|&b| char::from(b)).collect();
    let mut stats = ShiftResult {
        output: String::new(),
        events: 0,
        clipped: 0,
        removed: 0,
    };
    let shifted = if ext == "srt" {
        shift_srt(&text, delay, &mut stats)?
    } else {
        shift_ass(&text, delay, &mut stats)?
    };
    if stats.events == 0 {
        return Err("Нет событий субтитров с таймингом".into());
    }
    let stem = p
        .file_stem()
        .ok_or("Некорректное имя файла субтитров")?
        .to_string_lossy();
    let destination = p
        .parent()
        .and_then(Path::parent)
        .ok_or("Нет родительской папки для результата субтитров")?;
    let out = destination.join(format!(
        "{stem}-new.{}",
        p.extension()
            .ok_or("Некорректное расширение")?
            .to_string_lossy()
    ));
    if out.exists() {
        return Err("Файл результата уже существует".into());
    }
    crate::sync_output::write_visible(&out, |file| {
        file.write_all(bom)?;
        file.write_all(&shifted.chars().map(|c| c as u8).collect::<Vec<_>>())
    })?;
    stats.output = out.to_string_lossy().into_owned();
    Ok(stats)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ass_preserves_styles_and_text() {
        let d = tempfile::tempdir().unwrap();
        let source = d.path().join("Полные");
        fs::create_dir(&source).unwrap();
        let p = source.join("01.ass");
        let text="[Script Info]\r\nTitle: Example\r\n[Events]\r\nFormat: Layer, Start, End, Style, Text\r\nDialogue: 0,0:00:02.00,0:00:03.50,Default,{\\pos(1,2)}hello, world\r\nComment: 0,0:00:00.10,0:00:00.30,Default,old\r\n";
        fs::write(&p, text).unwrap();
        let r = shift(p.to_str().unwrap(), -989).unwrap();
        assert_eq!((r.events, r.removed), (2, 1));
        assert_eq!(Path::new(&r.output), d.path().join("01-new.ass"));
        assert!(!source.join("01-new.ass").exists());
        let output = fs::read_to_string(&r.output).unwrap();
        assert!(output.contains("0:00:01.01,0:00:02.51,Default,{\\pos(1,2)}hello, world\r\n"));
        assert_eq!(fs::read_to_string(&p).unwrap(), text);
        assert!(shift(p.to_str().unwrap(), 100).is_err());
        assert_eq!(fs::read_to_string(&r.output).unwrap(), output);
    }
    #[test]
    fn srt_shift_and_clip() {
        let d = tempfile::tempdir().unwrap();
        let source = d.path().join("Полные");
        fs::create_dir(&source).unwrap();
        let p = source.join("02.srt");
        fs::write(&p,"1\r\n00:00:00,500 --> 00:00:02,000\r\nhello\r\n\r\n2\r\n00:00:03,000 --> 00:00:04,000\r\nworld\r\n").unwrap();
        let r = shift(p.to_str().unwrap(), -995).unwrap();
        assert_eq!(r.clipped, 1);
        assert_eq!(Path::new(&r.output), d.path().join("02-new.srt"));
        assert!(fs::read_to_string(r.output)
            .unwrap()
            .contains("00:00:00,000 --> 00:00:01,005"));
    }
    #[test]
    fn offsets_all_cues_in_both_directions() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Полные");
        fs::create_dir(&source).unwrap();
        for delay in [-990_i64, 990] {
            for ass in [true, false] {
                let ext = if ass { "ass" } else { "srt" };
                let p = source.join(format!("{delay}.{ext}"));
                let mut input = if ass {
                    "[Events]\r\nFormat: Layer, Start, End, Style, Text\r\n".to_string()
                } else {
                    String::new()
                };
                let mut expected = input.clone();
                for (idx, start) in [5_000_i64, 60_000, 1_280_000].into_iter().enumerate() {
                    let end = start + 2_500;
                    let line = |a, b| {
                        if ass {
                            format!(
                                "Dialogue: 0,{},{},Default,Line {}\r\n",
                                time_string(a, true),
                                time_string(b, true),
                                idx + 1
                            )
                        } else {
                            format!(
                                "{}\r\n{} --> {}\r\nLine {}\r\n\r\n",
                                idx + 1,
                                time_string(a, false),
                                time_string(b, false),
                                idx + 1
                            )
                        }
                    };
                    input.push_str(&line(start, end));
                    expected.push_str(&line(start + delay, end + delay));
                }
                fs::write(&p, &input).unwrap();
                let result = shift(p.to_str().unwrap(), delay).unwrap();
                assert_eq!(result.events, 3);
                assert_eq!(Path::new(&result.output), dir.path().join(format!("{delay}-new.{ext}")));
                assert_eq!(fs::read_to_string(result.output).unwrap(), expected);
                assert_eq!(fs::read_to_string(p).unwrap(), input);
            }
        }
    }
}
