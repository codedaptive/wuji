//! write_zone_pauses: after-publish's pause of each zone land left in place, written into its zone folder when that
//! folder stands at the zone's tip (SPEC-cli 06, "A zone left in place pauses in its zone folder").
//! No sibling test: it writes the pause file through land; the integration tests
//! crates/cli/tests/across_kits/zone_pause/after_publish_pause.rs cover a pause written and a zone with no folder.

use gitio::Git;
use wuji_types::{ZoneMove, ZoneReplayPause};
use wuji_system::System;

use super::ZonePauseOutcome;
use verbs::zone_folder_move::{FollowedFolder, ZoneFolderOutcome};

pub fn write_zone_pauses(
    git: &Git,
    zones: &[(ZoneMove, FollowedFolder)],
    pauses: Vec<ZoneReplayPause>,
) -> Vec<(String, ZonePauseOutcome)> {
    pauses
        .into_iter()
        .map(|pause| {
            let followed = zones
                .iter()
                .find(|(zone_move, _)| matches!(zone_move, ZoneMove::Conflicted { zone, .. } if *zone == pause.zone))
                .map(|(_, followed)| followed);
            let outcome = match followed {
                Some(FollowedFolder::Brought(
                    ZoneFolderOutcome::AtTip { folder } | ZoneFolderOutcome::Moved { folder },
                )) => match land::pause_zone_replay(git, &System, folder, &pause) {
                    Ok(_) => ZonePauseOutcome::Paused { folder: folder.clone(), commit: pause.commit.clone() },
                    Err(error) => ZonePauseOutcome::NotPaused { why: error.to_string() },
                },
                None | Some(FollowedFolder::Brought(ZoneFolderOutcome::NoFolder)) => ZonePauseOutcome::NoFolder,
                Some(
                    FollowedFolder::OnMerge(folder)
                    | FollowedFolder::Brought(
                        ZoneFolderOutcome::Refused { folder, .. } | ZoneFolderOutcome::Failed { folder, .. },
                    ),
                ) => ZonePauseOutcome::NotAtTip { folder: folder.clone() },
            };
            (pause.zone, outcome)
        })
        .collect()
}
