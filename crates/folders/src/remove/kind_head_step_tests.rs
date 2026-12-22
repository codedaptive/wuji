// codechi:test zut

use super::{kind_head_step, RemoveStep};
use crate::record::FolderKind;

#[test]
fn kind_head_step_checks_kind_before_head() {
    for (kind, expected, head, answer) in [
        (FolderKind::Zone, "", "refs/heads/zone/a", Some(RemoveStep::ZoneFolder)),
        (FolderKind::Zone, "same", "same", Some(RemoveStep::ZoneFolder)),
        (FolderKind::Request, "refs/heads/req/a/b", "refs/heads/req/a/c", Some(RemoveStep::OffBranch)),
        (FolderKind::Request, "refs/heads/req/a/b", "refs/heads/req/a/b", None),
    ] {
        assert_eq!(kind_head_step(kind, expected, head), answer, "{kind:?}, {expected}, {head}");
    }
}
