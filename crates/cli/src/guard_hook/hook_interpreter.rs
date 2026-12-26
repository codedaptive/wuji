pub fn hook_interpreter(head: &[u8]) -> Option<String> {
    let rest = head.strip_prefix(b"#!")?;
    let end = rest.iter().position(|byte| matches!(byte, b'\r' | b'\n'))?;
    let line = std::str::from_utf8(&rest[..end]).ok()?;
    let (_, command) = line.rsplit_once('/').or_else(|| line.rsplit_once('\\'))?;
    command.split(' ').next().map(str::to_string)
}
