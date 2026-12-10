//! What `ccwuji publish-hotfix` reads from its line.
//! A bare type; parse_publish_hotfix_args_tests exercises it.

/// `commit`: the word naming the hotfix commit, resolved by git when the verb runs. `push`: false under --no-push.
/// `catch_up`: true under --catch-up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishHotfixArgs {
    pub commit: String,
    pub push: bool,
    pub catch_up: bool,
}
