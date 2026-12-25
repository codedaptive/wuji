use super::FullVersion;

pub(crate) fn parse_full_version(text: &str) -> Option<FullVersion> {
    let mut parts = text.split('.').map(number);
    let version = FullVersion { major: parts.next()??, minor: parts.next()??, patch: parts.next()?? };
    parts.next().is_none().then_some(version)
}

fn number(part: &str) -> Option<u64> {
    let digits = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    let plain = part == "0" || !part.starts_with('0');
    (digits && plain).then(|| part.parse().ok()).flatten()
}
