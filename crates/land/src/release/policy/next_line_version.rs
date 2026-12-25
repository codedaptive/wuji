use super::{FullVersion, LineVersion, ReleaseAsk};

pub(crate) fn next_line_version(ask: &ReleaseAsk, current: Option<&FullVersion>) -> Option<LineVersion> {
    match ask {
        ReleaseAsk::Version(version) => Some(version.clone()),
        ReleaseAsk::Feature => {
            let current = current?;
            Some(LineVersion { major: current.major, minor: current.minor.checked_add(1)? })
        }
        ReleaseAsk::Major => Some(LineVersion { major: current?.major.checked_add(1)?, minor: 0 }),
    }
}
