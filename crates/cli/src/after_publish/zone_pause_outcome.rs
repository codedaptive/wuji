//! ZonePauseOutcome: what after-publish did about one zone's paused replay. A bare type; zone_left_lines_tests,
//! zone_pause_part_tests, paused_field_tests and after_publish_report_tests exercise each variant.

use std::path::PathBuf;

use wuji_types::Oid;

/// Found: the zone was already paused in `folder` (its pause file names `commit`), so it was left out of land's call
/// and its folder untouched. The other four are for a zone land left in place (ZoneMove::Conflicted). Paused: its
/// pause was written by this run into `folder`, standing at the zone's tip; `commit` is the one whose replay
/// conflicted. NotPaused: its folder stood at the tip but pause_zone_replay refused, for `why`. NoFolder: it has no
/// zone folder. NotAtTip: its zone folder was refused, failed or stands on a partner merge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZonePauseOutcome {
    Found { folder: PathBuf, commit: Oid },
    Paused { folder: PathBuf, commit: Oid },
    NotPaused { why: String },
    NoFolder,
    NotAtTip { folder: PathBuf },
}
