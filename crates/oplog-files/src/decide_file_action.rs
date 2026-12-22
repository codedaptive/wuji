use super::FileAction;

pub(crate) fn decide_file_action(old_there: bool, new_there: bool) -> FileAction {
    match (old_there, new_there) {
        (true, false) => FileAction::Rename,
        (true, true) => FileAction::LeaveOld,
        (false, _) => FileAction::Nothing,
    }
}
