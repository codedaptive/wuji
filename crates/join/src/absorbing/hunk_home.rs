use super::HunkPlace;
use wuji_types::LineHunk;

pub(crate) fn hunk_home<C: Clone + PartialEq>(
    hunk: &LineHunk,
    origins: &[Option<C>],
    rewritable: &[C],
    held_why: &str,
) -> HunkPlace<C> {
    let considered: Vec<&Option<C>> = if hunk.old_count > 0 {
        origins.iter().skip(hunk.old_start).take(hunk.old_count).collect()
    } else {
        hunk.old_start.checked_sub(1).into_iter().chain([hunk.old_start]).filter_map(|i| origins.get(i)).collect()
    };
    let Some(commits) = considered.into_iter().map(Option::as_ref).collect::<Option<Vec<&C>>>() else {
        return HunkPlace::Left("no commit of this request touched these lines".to_string());
    };
    let Some((first, rest)) = commits.split_first() else {
        return HunkPlace::Left("no commit of this request touched these lines".to_string());
    };
    if commits.iter().any(|c| !rewritable.contains(c)) {
        return HunkPlace::Left(held_why.to_string());
    }
    if rest.iter().any(|c| c != first) {
        return HunkPlace::Left("more than one commit of this request last touched these lines".to_string());
    }
    HunkPlace::Home((*first).clone())
}
