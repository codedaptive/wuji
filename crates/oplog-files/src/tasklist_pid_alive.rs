#[cfg_attr(unix, allow(dead_code))]
pub(crate) fn tasklist_pid_alive(exit_success: bool, stdout: &[u8], pid: u32) -> bool {
    if !exit_success {
        return true;
    }
    let body = stdout.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(stdout);
    body.split(|&b| b == b'\n').any(|line| line_says_alive(line, pid))
}

fn line_says_alive(line: &[u8], pid: u32) -> bool {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    if !line.starts_with(b"\"") {
        return false;
    }
    match csv_fields(line) {
        None => true,
        Some(fields) => fields.get(1).is_some_and(|field| pid_field_alive(field, pid)),
    }
}

fn pid_field_alive(field: &[u8], pid: u32) -> bool {
    std::str::from_utf8(field)
        .ok()
        .filter(|text| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|text| text.parse::<u32>().ok())
        .is_none_or(|row_pid| row_pid == pid)
}

fn csv_fields(line: &[u8]) -> Option<Vec<Vec<u8>>> {
    let mut fields = Vec::new();
    let mut field = Vec::new();
    let mut in_quotes = false;
    let mut bytes = line.iter().copied().peekable();
    while let Some(b) = bytes.next() {
        match (in_quotes, b) {
            (true, b'"') if bytes.peek() == Some(&b'"') => {
                field.push(b'"');
                bytes.next();
            }
            (true, b'"') => in_quotes = false,
            (false, b'"') => in_quotes = true,
            (false, b',') => fields.push(std::mem::take(&mut field)),
            _ => field.push(b),
        }
    }
    if in_quotes {
        return None;
    }
    fields.push(field);
    Some(fields)
}
