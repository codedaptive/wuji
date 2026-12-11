use crate::squash::{
    record_squash, squash_bounds, squash_commit, HookedCommitSquashError, LandRefs, SquashAnswer, SquashStep,
};
use gitio::Git;
use join::{Receipts, Settled};

/// Squashes `refs/heads/zone/<zone>` onto the tip of `refs/heads/<origin_branch>`. The zone tip at its merge base
/// with origin: Nothing. Otherwise the zone's changes since the merge base are merged onto origin, with origin as
/// the attribute source (checked to exist first): conflicted, Conflicted with the files and nothing written but
/// git's tree objects. Clean: a commit of the merged tree with origin as its only parent, its message naming each
/// request's commits and carrying Wuji-Change-Id, Wuji-Zone and Wuji-Squash-Of. `message`, trimmed and not
/// empty, leads the message in place of Wuji's `<zone>: <n> requests` subject; the request lines and trailers
/// follow it as without one. The change ID is the prior squash's while that one is not in origin, else a new one.
///
/// The zone's changes merge onto origin with each conflicted path `receipts` matches settled to origin's side
/// first (settle_receipts, in squash_commit); the answer comes with the paths so settled, each once, in the order
/// first settled, and Nothing with none.
///
/// The commit is made through Git::commit_with_hooks by hooked_squash_commit (pre-commit, then commit-msg; author
/// and committer None, left to git's settings) before the repeat check, on every squash that has a commit to make:
/// Nothing and Conflicted run no hooks. A refusing hook is Refused with nothing committed and no op, even on a repeat
/// that would have answered Same. The message commit-msg leaves must read back as read_squash and read_prior_squash
/// read it: every Change-Id of the spelling oplog's pick reads a change ID (Wuji-Change-Id, or the old
/// Mortar-Change-Id only when no Wuji one is there; else Unreadable naming Wuji-Change-Id), the last value of each
/// written trailer kept unchanged, and the same requests; else Unreadable, before any ref or op, the hooked commit
/// left unreachable. The commit already at the squash ref with the same tree, parent and hooked message answers Same:
/// that prior commit, no ref, no op, the hooked commit left unreachable; so a commit-msg hook that rewrites the
/// same way each time still answers Same on a repeat. Otherwise one op moves the squash ref from the prior commit
/// (or from absent) to the hooked commit: Made. So a new message on an unchanged squash is a new commit with the
/// same change ID. Every other refusal is a SquashError, as Squash.
pub fn squash_with_commit_hooks_settling(
    git: &Git,
    refs: &LandRefs,
    zone: &str,
    actor: &str,
    message: Option<&str>,
    receipts: &Receipts,
) -> Result<Settled<SquashAnswer>, HookedCommitSquashError> {
    let (origin, source, base) = squash_bounds(git, refs, zone)?;
    let Settled { answer, settled } = squash_commit(git, zone, &origin, source, &base, message, receipts)?;
    let answer = match answer {
        SquashStep::Answered(answer) => answer,
        SquashStep::New(new) => record_squash(git, "land-squash", new, actor)?,
    };
    Ok(Settled { answer, settled })
}
