//! Local executable version queries; no network traffic or shell invocation.
use crate::{engine, model::Settings};
use std::{
    io::{Read, Seek, SeekFrom},
    path::Path,
    thread,
    time::{Duration, Instant},
};

fn parse(tool: &str, output: &str) -> Option<String> {
    let prefix = match tool {
        "ffmpeg" => "ffmpeg version ",
        "eac3to" => "eac3to ",
        "qaac" => "qaac ",
        "mkvmerge" => "mkvmerge ",
        "mkvpropedit" => "mkvpropedit ",
        _ => return None,
    };
    output.lines().find_map(|line| {
        let line = line.trim();
        let lower = line.to_ascii_lowercase();
        let rest = if lower.starts_with(prefix) {
            line.get(prefix.len()..)?
        } else if tool == "qaac" && lower.starts_with("qaac64 ") {
            line.get(7..)?
        } else {
            return None;
        };
        let rest = rest.strip_prefix("version ").unwrap_or(rest);
        let version = rest.split(|c: char| c.is_whitespace() || c == ',').next()?;
        let version = version.trim_start_matches(['v', 'V']);
        let ffmpeg_snapshot = tool == "ffmpeg"
            && (version.starts_with("N-")
                || version.starts_with("git-")
                || version
                    .strip_prefix('n')
                    .is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit())));
        if version.starts_with(|c: char| c.is_ascii_digit()) || ffmpeg_snapshot {
            Some(version.chars().take(120).collect())
        } else {
            None
        }
    })
}

fn probe(tool: &str, path: &str) -> Option<String> {
    let cwd = Path::new(path).parent()?;
    let mut command = engine::cmd(path, cwd).ok()?;
    match tool {
        "eac3to" => {} // The no-argument help banner contains the installed version.
        "ffmpeg" => {
            command.arg("-version");
        }
        "qaac" => {
            command.arg("--check");
        }
        _ => {
            command.arg("--version");
        }
    }
    // A temporary file avoids blocking the child on a full pipe.
    let mut output = tempfile::tempfile().ok()?;
    command
        .stdout(output.try_clone().ok()?)
        .stderr(output.try_clone().ok()?);
    let mut child = command.spawn().ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() < Duration::from_secs(5) => {
                thread::sleep(Duration::from_millis(40));
            }
            _ => {
                engine::kill(&mut child);
                return None;
            }
        }
    }
    output.seek(SeekFrom::Start(0)).ok()?;
    let mut bytes = Vec::new();
    output.take(65_536).read_to_end(&mut bytes).ok()?;
    parse(tool, &crate::tool_output::decode(&bytes))
}

pub(crate) fn eac3to_version_at_least(version: &str, minimum: (u32, u32)) -> bool {
    let mut parts = version.split('.');
    let Some(major) = parts.next().and_then(|v| v.parse::<u32>().ok()) else { return false; };
    let Some(minor) = parts.next().and_then(|v| v.parse::<u32>().ok()) else { return false; };
    (major, minor) >= minimum
}

pub(crate) fn require_eac3to(settings: &Settings, minimum: (u32, u32)) -> Result<(), String> {
    let version = probe("eac3to", &settings.tools.eac3to);
    if version.as_deref().is_some_and(|v| eac3to_version_at_least(v, minimum)) {
        return Ok(());
    }
    Err(format!("Выбранные параметры требуют eac3to {}.{:02} или новее (установленная версия: {}). Обновите утилиту или отключите параметры в настройках аудио.",
        minimum.0, minimum.1, version.as_deref().unwrap_or("не определена")))
}

pub(crate) fn installed(settings: &Settings) -> [Option<String>; 5] {
    let tools = &settings.tools;
    thread::scope(|scope| {
        let queries = [
            ("eac3to", tools.eac3to.as_str()),
            ("ffmpeg", tools.ffmpeg.as_str()),
            ("qaac", tools.qaac.as_str()),
            ("mkvmerge", tools.mkvmerge.as_str()),
            ("mkvpropedit", tools.mkvpropedit.as_str()),
        ];
        queries
            .map(|(name, path)| scope.spawn(move || probe(name, path)))
            .map(|handle| handle.join().ok().flatten())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compares_eac3to_versions() {
        assert!(!eac3to_version_at_least("3.66", (4, 1)));
        assert!(!eac3to_version_at_least("4.04", (4, 5)));
        assert!(eac3to_version_at_least("4.05", (4, 5)));
        assert!(eac3to_version_at_least("4.10", (4, 5)));
        assert!(eac3to_version_at_least("5.00", (4, 5)));
        assert!(!eac3to_version_at_least("unknown", (4, 5)));
    }
    #[test]
    fn detects_versions_and_rejects_errors() {
        for (tool, line, expected) in [
            ("eac3to", "eac3to v3.34", "3.34"),
            ("qaac", "qaac 2.87, CoreAudioToolbox 7.10", "2.87"),
            ("mkvmerge", "mkvmerge v92.0 ('Everglow') 64-bit", "92.0"),
            ("mkvpropedit", "mkvpropedit v92.0", "92.0"),
            ("ffmpeg", "ffmpeg version N-118233-g123", "N-118233-g123"),
            ("ffmpeg", "ffmpeg version n7.1.1", "n7.1.1"),
            ("ffmpeg", "ffmpeg version 7.1.1-full_build", "7.1.1-full_build"),
        ] {
            assert_eq!(parse(tool, line).as_deref(), Some(expected));
        }
        assert_eq!(parse("qaac", "qaac error: DLL not found"), None);
        assert_eq!(parse("eac3to", "not found"), None);
        let mut settings = Settings::default();
        settings.tools.eac3to.clear();
        settings.tools.ffmpeg.clear();
        settings.tools.qaac.clear();
        settings.tools.mkvmerge.clear();
        settings.tools.mkvpropedit.clear();
        assert_eq!(installed(&settings), [None, None, None, None, None]);
    }
}
