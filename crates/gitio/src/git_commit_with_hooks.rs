//! Git::commit_with_hooks: a commit made once the repository's commit hooks pass. It peels the tree id to its tree
//! (ccvcslib's question 59, `tree_with_paths`, with no paths, read by peeled_tree), asks ccvcslib's question 91
//! (`commit_with_hooks_signed_if_configured`, question 74's commit signed when git's config says commits are signed)
//! in the repository and converts the answer; hooked_commit_outcome_from_vcs_tests and
//! vcs_person_tests cover the conversions, and ccvcslib's own tests how the hooks run.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::hooked_commit_outcome_from_vcs::hooked_commit_outcome_from_vcs;
use crate::peeled_tree::peeled_tree;
use crate::vcs_person::vcs_person;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::time::SystemTime;
use wuji_types::{GitError, HookedCommitOutcome, Oid, Person};

impl Git {
    /// Runs the pre-commit hook, then the commit-msg hook, on a commit of `tree` with `parents`, and when neither
    /// refuses writes it as commit_tree does, with the message as commit-msg left it. Author and committer as
    /// commit_tree takes them: None leaves that identity to git's settings, a person with no date is recorded now.
    /// `tree` may be any tree-ish git's read-tree takes (a commit, an annotated tag, a tree), and its tree is used; an
    /// id that names none is git's read-tree failure, before any hook runs.
    ///
    /// git finds and runs the hooks (`core.hooksPath`, else the common store's `hooks/`; a missing or non-executable
    /// hook skipped) at the top of `repo`'s work tree (bare: its git dir), on a private index holding `tree`, with
    /// `GIT_EDITOR=:` and the user's locale. ccvcslib's environment reaches them. pre-commit's refusal skips commit-msg. The folder's own index
    /// and files are never written, no ref moves, and the commit holds `tree` whatever a hook adds to the index. No
    /// time limit on the hooks; no skip.
    ///
    /// Once the hooks pass, the commit is signed exactly when `commit.gpgSign` is true in the config git reads in the
    /// repository, with the key, format and program that config names; gitio reads no signing key. A signing that
    /// fails is the GitError `signing_failed()` reads, the hooks have run, and nothing referenced moves: the unsigned
    /// commit written first is left unreferenced.
    ///
    /// Refused: the hook's name, exit code (128 plus the signal for a hook killed by one) and its stdout then stderr
    /// as one text; nothing committed. Errors: commit_tree's refusals before anything runs, a message commit-msg
    /// leaves unreadable, not UTF-8 or holding NUL, a failure setting the private index to `tree`, a hook run with no
    /// exit code, and a hook that cannot run (ccvcslib answers Unavailable: a GitError with no code), each a GitError.
    pub fn commit_with_hooks(
        &self,
        tree: &Oid,
        parents: &[Oid],
        message: &str,
        author: Option<&Person>,
        committer: Option<&Person>,
    ) -> Result<HookedCommitOutcome, GitError> {
        let now = SystemTime::now();
        let vcs = GitVcs::default();
        let id = Revision(tree.as_str().to_string());
        hooked_commit_outcome_from_vcs(vcs.commit_with_hooks_signed_if_configured(
            &self.repo,
            &peeled_tree(vcs.tree_with_paths(&self.repo, &id, &id, &[]))?,
            &parents.iter().map(|parent| Revision(parent.as_str().to_string())).collect::<Vec<_>>(),
            message,
            author.map(|person| vcs_person(person, now)),
            committer.map(|person| vcs_person(person, now)),
        ).map_err(git_error_from_vcs_error)?)
    }
}
