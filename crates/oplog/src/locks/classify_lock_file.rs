use super::lock_file_kind::LockFileKind;

pub(super) fn classify_lock_file(name: &str) -> Option<(String, LockFileKind)> {
    if name.ends_with(".lock") {
        return Some((name.to_owned(), LockFileKind::Lock));
    }
    let (prefix, suffix) = name.rsplit_once(".lock.")?;
    let kind = match suffix {
        "takeover" => LockFileKind::Takeover,
        _ => {
            let (tag, pair) = suffix.split_once('-')?;
            let (first, second) = pair.split_once('-')?;
            if !digits(first) {
                return None;
            }
            match tag {
                "takeover.reap" if digits(second) => LockFileKind::Reap,
                "wait" if second.len() == 32 && second.bytes().all(|b| b.is_ascii_hexdigit()) => LockFileKind::Ticket,
                _ => return None,
            }
        }
    };
    Some((format!("{prefix}.lock"), kind))
}

fn digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit())
}
