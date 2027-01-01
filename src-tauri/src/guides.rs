//! Fixed documentation links, opened using the operating system's browser.
fn guide_url(tool: &str) -> Option<&'static str> {
    match tool {
        "eac3to" => Some("https://www.rationalqm.us/board/viewforum.php?f=18"),
        "ffmpeg" => Some("https://ffmpeg.org/documentation.html"),
        "qaac" => Some("https://github.com/nu774/qaac/wiki"),
        "mkvmerge" => Some("https://mkvtoolnix.download/doc/mkvmerge.html"),
        "mkvpropedit" => Some("https://mkvtoolnix.download/doc/mkvpropedit.html"),
        _ => None,
    }
}

fn update_url(tool: &str) -> Option<&'static str> {
    match tool {
        "eac3to" => Some("https://www.videohelp.com/software/eac3to"),
        "ffmpeg" => Some("https://ffmpeg.org/download.html"),
        "qaac" => Some("https://github.com/nu774/qaac/releases"),
        "mkvmerge" | "mkvpropedit" => Some("https://mkvtoolnix.download/downloads.html"),
        _ => None,
    }
}

pub(crate) fn open(tool: &str) -> Result<(), String> {
    launch(guide_url(tool).ok_or("Неизвестная утилита")?)
}

pub(crate) fn open_update(tool: &str) -> Result<(), String> {
    launch(update_url(tool).ok_or("Неизвестная утилита")?)
}

pub(crate) fn open_project_repository() -> Result<(), String> {
    launch("https://github.com/Saurjke/DUB-Workbench")
}

fn launch(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    let mut command = {
        use std::os::windows::process::CommandExt;
        let root = std::env::var_os("SystemRoot").ok_or("SystemRoot не задан")?;
        let mut command = std::process::Command::new(
            std::path::PathBuf::from(root)
                .join("System32")
                .join("rundll32.exe"),
        );
        command
            .arg("url.dll,FileProtocolHandler")
            .creation_flags(0x0800_0000);
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    let mut child = command.arg(url).spawn().map_err(|e| e.to_string())?;
    // Reap the launcher outside the IPC thread; the user's browser is independent.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_only_known_utilities() {
        for tool in ["eac3to", "ffmpeg", "qaac", "mkvmerge", "mkvpropedit"] {
            assert!(guide_url(tool).is_some_and(|url| url.starts_with("https://")));
            assert!(update_url(tool).is_some_and(|url| url.starts_with("https://")));
        }
        assert_eq!(guide_url("https://example.org"), None);
        assert!(open("unknown").is_err());
        assert!(open_update("unknown").is_err());
    }
}
