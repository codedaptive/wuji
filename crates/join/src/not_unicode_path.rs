use std::path::PathBuf;

#[cfg(unix)]
pub(crate) fn not_unicode_path(before: &str, after: &str) -> PathBuf {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    PathBuf::from(OsString::from_vec([before.as_bytes(), &[0xFF], after.as_bytes()].concat()))
}

#[cfg(windows)]
pub(crate) fn not_unicode_path(before: &str, after: &str) -> PathBuf {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    let wide: Vec<u16> = before.encode_utf16().chain([0xD800]).chain(after.encode_utf16()).collect();
    PathBuf::from(OsString::from_wide(&wide))
}
