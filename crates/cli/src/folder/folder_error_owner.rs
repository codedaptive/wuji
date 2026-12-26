use verbs::folder::partly_removed_report;
use verbs::report::Holder;
use wuji_types::FolderError;

pub fn folder_error_owner(error: &FolderError, own_folder: bool, holder: Holder) -> Option<String> {
    let owner = match error {
        FolderError::ZoneBranchMissing { .. } | FolderError::ZoneFolder { .. } => "the zone's coordinator".to_string(),
        FolderError::NotAFolder { .. } if own_folder => holder.owner().to_string(),
        FolderError::NotAFolder { path, .. } => format!("whoever put {} there", path.display()),
        FolderError::BelowFloor(_) => "whoever runs this machine".to_string(),
        FolderError::BranchCheckedOut { path, .. } => format!("the agent working in {}", path.display()),
        FolderError::NotJoined { .. } => holder.owner().to_string(),
        FolderError::NotOnParent { .. } => Holder::Checkout.owner().to_string(),
        FolderError::PartlyRemoved { path, .. } => return partly_removed_report("folder", error, path).owner,
        _ => return None,
    };
    Some(owner)
}
