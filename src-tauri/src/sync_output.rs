//! Shared non-overwriting output writer for Chapter Sync and Subtitle Sync.
use std::{fs::File, io, path::Path};

/// Write the complete result before publishing it, then ensure the published
/// file is visible. Never overwrite another file at the destination.
pub(crate) fn write_visible(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> Result<(), String> {
    let parent = path.parent().ok_or("Нет папки результата")?;
    // A non-dot prefix also avoids hidden temporary names on SMB shares.
    let mut temp = tempfile::Builder::new()
        .prefix("dub-sync-")
        .tempfile_in(parent)
        .map_err(|e| e.to_string())?;
    write(temp.as_file_mut()).map_err(|e| e.to_string())?;
    // Close the persisted file handle before changing Windows attributes.
    drop(temp.persist_noclobber(path).map_err(|e| e.error.to_string())?);
    ensure_visible(path).map_err(|e| {
        format!("Файл создан, но не удалось снять атрибуты скрытого/временного файла: {}: {e}", path.display())
    })
}

#[cfg(windows)]
fn set_attributes(path: &Path, attributes: u32) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::SetFileAttributesW;
    // Canonical Windows paths also handle long and UNC (network share) paths.
    let absolute = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let wide: Vec<u16> = absolute.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: wide is a live NUL-terminated UTF-16 pathname; the API does not
    // retain the pointer. The attribute mask is passed by value.
    if unsafe { SetFileAttributesW(wide.as_ptr(), attributes) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(windows)]
fn ensure_visible(path: &Path) -> io::Result<()> {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_TEMPORARY,
    };
    let attributes = std::fs::metadata(path)?.file_attributes();
    let unwanted = FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_TEMPORARY;
    if attributes & unwanted == 0 {
        return Ok(());
    }
    let remaining = attributes & !unwanted & !FILE_ATTRIBUTE_NORMAL;
    set_attributes(path, if remaining == 0 { FILE_ATTRIBUTE_NORMAL } else { remaining })?;
    if std::fs::metadata(path)?.file_attributes() & unwanted != 0 {
        return Err(io::Error::other("Windows did not clear the file attributes"));
    }
    Ok(())
}

#[cfg(not(windows))]
fn ensure_visible(_path: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write};

    #[test]
    fn result_is_complete_and_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("result-new.xml");
        write_visible(&path, |f| f.write_all(b"first")).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"first");
        assert!(write_visible(&path, |f| f.write_all(b"second")).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"first");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            use windows_sys::Win32::Storage::FileSystem::{
                FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_TEMPORARY,
            };
            assert_eq!(fs::metadata(&path).unwrap().file_attributes()
                & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_TEMPORARY), 0);
        }
    }

    #[cfg(windows)]
    #[test]
    fn clears_hidden_attribute_on_existing_result() {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_ARCHIVE, FILE_ATTRIBUTE_HIDDEN};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hidden.xml");
        fs::write(&path, b"data").unwrap();
        set_attributes(&path, FILE_ATTRIBUTE_ARCHIVE | FILE_ATTRIBUTE_HIDDEN).unwrap();
        assert_ne!(fs::metadata(&path).unwrap().file_attributes() & FILE_ATTRIBUTE_HIDDEN, 0);
        ensure_visible(&path).unwrap();
        let attrs = fs::metadata(&path).unwrap().file_attributes();
        assert_eq!(attrs & FILE_ATTRIBUTE_HIDDEN, 0);
        assert_ne!(attrs & FILE_ATTRIBUTE_ARCHIVE, 0);
        assert_eq!(fs::read(&path).unwrap(), b"data");
    }

    #[test]
    fn failed_write_leaves_no_output() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("result-new.xml");
        let err = write_visible(&path, |f| {
            f.write_all(b"partial")?;
            Err(io::Error::other("simulated write failure"))
        });
        assert!(err.is_err());
        assert!(!path.exists());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}
