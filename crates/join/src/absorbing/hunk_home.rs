//! hunk_home: the own commit a hunk of a fix folds into, or why it stays in the folder. hunk_home_tests covers
//! a replacement, insertions between and beside one commit's lines, a line from before the base, a line of a commit
//! the zone holds, lines of two commits, an insertion into an empty file, and the order of the whys.

use super::lines::LineHunk;
use super::HunkPlace;

/// The home of `hunk`, whose old side is T's version of a path; `origins` are the own commits that last made each of
/// T's lines (None: no own commit), and `rewritable` the own commits the zone does not hold. The lines considered
/// are the hunk's old lines, or, for a pure insertion, the T lines on both sides of it that exist. It goes to C when
/// every considered line has origin C and C is rewritable. Otherwise it is left, the first why that applies: an
/// origin None or no line considered, then any origin not rewritable, then more than one origin.
pub(crate) fn hunk_home<C: Clone + PartialEq>(
    hunk: &LineHunk,
    origins: &[Option<C>],
    rewritable: &[C],
) -> HunkPlace<C> {
    let considered: Vec<&Option<C>> = if hunk.old_count > 0 {
        origins.iter().skip(hunk.old_start).take(hunk.old_count).collect()
    } else {
        hunk.old_start.checked_sub(1).into_iter().chain([hunk.old_start]).filter_map(|i| origins.get(i)).collect()
    };
    let Some(commits) = considered.into_iter().map(Option::as_ref).collect::<Option<Vec<&C>>>() else {
        return HunkPlace::Left("no commit of this request touched these lines");
    };
    let Some((first, rest)) = commits.split_first() else {
        return HunkPlace::Left("no commit of this request touched these lines");
    };
    if commits.iter().any(|c| !rewritable.contains(c)) {
        return HunkPlace::Left("the commit that last touched these lines is already in the zone");
    }
    if rest.iter().any(|c| c != first) {
        return HunkPlace::Left("more than one commit of this request last touched these lines");
    }
    HunkPlace::Home((*first).clone())
}
