//! Rewrites a request folder's record to a new base and partners, everything else in it as it was.
//! No unit test: it reads and writes a real record file; encode_record_and_partners_tests and
//! decode_record_and_partners_tests cover the text. tests/folders/partner_base.rs covers, in a throwaway repository: a rewrite to a merge base with
//! a partner and back to the zone tip with none changes base and partners only, every other record byte the same,
//! and leaves the request branch where it was; a zone folder refuses with ZoneFolder and its record is unchanged.

use std::path::Path;

use gitio::Git;

use super::read_record_and_partners::read_record_and_partners;
use super::{write_folder_record, FolderError};
use crate::plan::check_partner;
use crate::record::{FolderKind, FolderRecord, RecordRead, RecordedBase};

/// Writes the record of the request folder at `folder` with base.base as its base and base.partners as its
/// partners, every other field and the volume as read and no merge (a request record holds none), through
/// write_folder_record (whole or not at all), and returns the new record. Each partner's names are checked first
/// (check_partner: its zone, and its request when it names one), refused as Plan. Refuses a worktree with no
/// record as NotAFolder, a zone folder as ZoneFolder and an attempt folder as AttemptFolder, with nothing written.
/// Moves no ref and touches no file in the folder.
///
/// Takes no lock: the caller holds the join lock of the folder's zone (join-<zone>) while it rewrites.
pub fn rewrite_request_base(git: &Git, folder: &Path, base: &RecordedBase) -> Result<FolderRecord, FolderError> {
    for partner in &base.partners {
        check_partner(partner).map_err(FolderError::Plan)?;
    }
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let Some(RecordRead { record: existing, volume, .. }) = read_record_and_partners(&git_dir)? else {
        return Err(FolderError::NotAFolder {
            path: folder.to_path_buf(),
            reason: "a worktree with no Wuji folder record".to_string(),
        });
    };
    match existing.kind {
        FolderKind::Zone => {
            return Err(FolderError::ZoneFolder {
                path: folder.to_path_buf(),
                zone: existing.zone,
            })
        }
        FolderKind::Attempt(k) => return Err(FolderError::AttemptFolder { path: folder.to_path_buf(), k }),
        FolderKind::Request => {}
    }
    let record = FolderRecord {
        base: base.base.clone(),
        ..existing
    };
    let read = RecordRead { record, volume, partners: base.partners.clone(), merge: None };
    write_folder_record(&git_dir, &read)?;
    Ok(read.record)
}
