use super::next_line_version::next_line_version;
use super::{FullVersion, LineVersion, ReleaseAsk};

#[test]
fn next_line_version_rows() {
    let line = |major, minor| Some(LineVersion { major, minor });
    let full = |major, minor, patch| Some(FullVersion { major, minor, patch });
    let rows = [
        (ReleaseAsk::Feature, full(3, 2, 4), line(3, 3)),
        (ReleaseAsk::Major, full(3, 2, 4), line(4, 0)),
        (ReleaseAsk::Version(LineVersion { major: 3, minor: 2 }), full(5, 0, 0), line(3, 2)),
        (ReleaseAsk::Version(LineVersion { major: 3, minor: 2 }), None, line(3, 2)),
        (ReleaseAsk::Feature, None, None),
        (ReleaseAsk::Major, None, None),
        (ReleaseAsk::Feature, full(1, u64::MAX, 0), None),
        (ReleaseAsk::Major, full(u64::MAX, 0, 0), None),
    ];
    for (ask, current, expected) in rows {
        assert_eq!(next_line_version(&ask, current.as_ref()), expected, "{ask:?} {current:?}");
    }
}
