pub fn git_reads_absolute(text: &str, windows: bool) -> bool {
    if !windows {
        return text.starts_with('/');
    }
    match text.as_bytes() {
        [b'/' | b'\\', ..] => true,
        [drive, b':', b'/' | b'\\', ..] => drive.is_ascii_alphabetic(),
        _ => false,
    }
}
