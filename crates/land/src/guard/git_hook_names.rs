//! Every git hook name githooks(5) lists, in its order. A const only; chain_hook_names_tests and
//! decide_chained_hook_tests exercise it through the functions that read it.

/// The names a chain folder's file must have to be chained: chain_hook_names keeps only these, and
/// decide_chained_hook runs nothing else, so no hook name reaches outside the chain folder.
pub(crate) const GIT_HOOK_NAMES: [&str; 28] = [
    "applypatch-msg",
    "pre-applypatch",
    "post-applypatch",
    "pre-commit",
    "pre-merge-commit",
    "prepare-commit-msg",
    "commit-msg",
    "post-commit",
    "pre-rebase",
    "post-checkout",
    "post-merge",
    "pre-push",
    "pre-receive",
    "update",
    "proc-receive",
    "post-receive",
    "post-update",
    "reference-transaction",
    "push-to-checkout",
    "pre-auto-gc",
    "post-rewrite",
    "sendemail-validate",
    "fsmonitor-watchman",
    "p4-changelist",
    "p4-prepare-changelist",
    "p4-post-changelist",
    "p4-pre-submit",
    "post-index-change",
];
