use folders::folder_unsaved;
use gitio::Git;
use wuji_types::{FolderDisk, FolderError, FolderKind, ListedRecord, Presence, SkipKind, UnsavedOrSkipped};

use super::{joined_unknown_reason, FolderHolds, JoinedAnswer};
use verbs::config::SnapshotSettings;
use crate::status::{joined_from_reads, read_branch_reads};

const VERB: &str = "disk";

pub fn read_folder_holds(
    git: &Git,
    folder: &FolderDisk,
    settings: &SnapshotSettings,
    actor: &str,
) -> Result<Result<FolderHolds, SkipKind>, FolderError> {
    let unsaved = match folder_unsaved(git, &wuji_system::System, &folder.path, folder.volume)? {
        UnsavedOrSkipped::Counts(counts) => counts,
        UnsavedOrSkipped::Skipped(presence) => return Ok(Err(match presence {
            Presence::Gone { evidence } => SkipKind::Gone { evidence },
            Presence::Unreachable { why } => SkipKind::Unreachable { why },
            Presence::Present => SkipKind::Unreachable {
                why: "folders answered present for a folder it skipped".to_string(),
            },
        })),
    };
    let record = match &folder.record {
        ListedRecord::Folder(record) => record,
        ListedRecord::Checkout(_) => {
            return Ok(Ok(FolderHolds { unsaved, joined: JoinedAnswer::Unknown("a checkout".to_string()) }))
        }
    };
    let joined = match record.kind {
        FolderKind::Zone => JoinedAnswer::ZoneFolder,
        FolderKind::Request | FolderKind::Attempt(_) => {
            let in_folder = Git::new(folder.path.clone());
            match read_branch_reads(&in_folder, record, settings, actor, VERB, None) {
                Ok(reads) if joined_from_reads(&record.base, &reads) => JoinedAnswer::Joined,
                Ok(_) => JoinedAnswer::NotJoined,
                Err(refusal) => JoinedAnswer::Unknown(joined_unknown_reason(&refusal)),
            }
        }
    };
    Ok(Ok(FolderHolds { unsaved, joined }))
}
