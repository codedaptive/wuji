pub(crate) fn rename_lost_race(old_there: bool, new_there: bool) -> bool {
    !old_there && new_there
}
