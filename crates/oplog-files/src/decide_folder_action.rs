use super::FolderAction;

pub(crate) fn decide_folder_action(old_there: bool, new_there: bool) -> FolderAction {
    match (old_there, new_there) {
        (true, false) => FolderAction::Move,
        (true, true) => FolderAction::BothThere,
        (false, _) => FolderAction::Nothing,
    }
}
