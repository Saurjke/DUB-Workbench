//! Decode text emitted by external Windows tools without corrupting native UTF-8 output.
use std::borrow::Cow;

pub(crate) fn decode(bytes: &[u8]) -> Cow<'_, str> {
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
    if let Ok(text) = std::str::from_utf8(bytes) {
        return Cow::Borrowed(text);
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::Globalization::{GetACP, GetOEMCP};
        // SAFETY: These functions have no arguments and return system code-page IDs.
        let (ansi, oem) = unsafe { (GetACP(), GetOEMCP()) };
        if let Some(text) = legacy(bytes, ansi, oem) {
            return Cow::Owned(text);
        }
    }
    String::from_utf8_lossy(bytes)
}

#[cfg(windows)]
fn code_page(bytes: &[u8], page: u32) -> Option<String> {
    use windows_sys::Win32::Globalization::MultiByteToWideChar;
    if bytes.is_empty() {
        return Some(String::new());
    }
    let len = i32::try_from(bytes.len()).ok()?;
    // SAFETY: input is readable for len bytes; a null output with length zero
    // queries the required output size without writing any memory.
    let size = unsafe {
        MultiByteToWideChar(page, 0, bytes.as_ptr(), len, std::ptr::null_mut(), 0)
    };
    if size <= 0 {
        return None;
    }
    let mut wide = vec![0u16; usize::try_from(size).ok()?];
    // SAFETY: wide is writable for exactly size UTF-16 code units.
    let written = unsafe {
        MultiByteToWideChar(page, 0, bytes.as_ptr(), len, wide.as_mut_ptr(), size)
    };
    if written != size {
        return None;
    }
    String::from_utf16(&wide).ok()
}

#[cfg(windows)]
fn legacy(bytes: &[u8], ansi: u32, oem: u32) -> Option<String> {
    let native = code_page(bytes, ansi);
    // Russian legacy console tools can write either Windows-1251 or OEM 866.
    // Prefer ANSI unless the OEM interpretation has stronger Cyrillic evidence.
    // In particular, avoid selecting OEM solely because of an isolated accent.
    if ansi == 1251 && oem == 866 {
        if let (Some(a), Some(o)) = (&native, code_page(bytes, oem)) {
            if russian_score(&o) > russian_score(a) + 2 {
                return Some(o);
            }
        }
    }
    native.or_else(|| code_page(bytes, oem))
}

#[cfg(windows)]
fn russian_score(text: &str) -> i32 {
    text.chars().map(|ch| match ch {
        'А'..='Я' | 'а'..='я' | 'Ё' | 'ё' => 2,
        '\u{2500}'..='\u{259f}' | '\u{fffd}' => -4,
        ch if !ch.is_ascii() => -1,
        _ => 0,
    }).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utf8_paths_and_bom_are_preserved() {
        let path = "Creating file E:\\Аниме\\日本語\\результат.ac3";
        assert_eq!(decode(path.as_bytes()), path);
        let mut bom = vec![0xef, 0xbb, 0xbf];
        bom.extend_from_slice(path.as_bytes());
        assert_eq!(decode(&bom), path);
        assert_eq!(decode(b"process: 100%"), "process: 100%");
    }
    #[cfg(windows)]
    #[test]
    fn russian_ansi_and_oem_paths() {
        let expected = "Creating file E:\\Аниме\\result.ac3";
        let ansi = b"Creating file E:\\\xC0\xED\xE8\xEC\xE5\\result.ac3";
        let oem = b"Creating file E:\\\x80\xAD\xA8\xAC\xA5\\result.ac3";
        assert_eq!(legacy(ansi, 1251, 866).as_deref(), Some(expected));
        assert_eq!(legacy(oem, 1251, 866).as_deref(), Some(expected));
    }
}
