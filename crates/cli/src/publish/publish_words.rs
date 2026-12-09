//! PublishWords: what `ccwuji publish`'s words ask for. A bare type with no test of its own: parse_publish_args_tests
//! covers every value it is given.

/// `push`: false under --no-push (the remote is never read). `catch_up`: true under --catch-up, which lets a remote
/// behind the local origin branch be caught up by this publish's push.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct PublishWords {
    pub push: bool,
    pub catch_up: bool,
}
