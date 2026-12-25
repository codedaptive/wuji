use std::path::PathBuf;
use wuji_api::GitHistory;
use wuji_types::{JoinRunError, Oid, Partner, PartnerFiles};

pub(crate) fn partner_first<G: ?Sized + GitHistory>(
    git: &G,
    first_parent: &Oid,
    recorded: &[Partner],
    conflicted: &[PathBuf],
) -> Result<Vec<PartnerFiles>, JoinRunError> {
    let mut partners = Vec::new();
    for partner in recorded {
        let changed = git.changed_files(first_parent, &partner.tip).map_err(JoinRunError::Git)?;
        let files: Vec<PathBuf> = conflicted.iter().filter(|file| changed.contains(file)).cloned().collect();
        if !files.is_empty() {
            partners.push(PartnerFiles { zone: partner.zone.clone(), request: partner.request.clone(), files });
        }
    }
    Ok(partners)
}
