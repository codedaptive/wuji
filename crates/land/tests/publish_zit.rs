// codechi:test zut
//! Zone integration tests of publish, run through land_batch_checked_settling (no receipts) and
//! publish_with_push_judged_recorded under the empty rule (REQUIRE_NONE), evidence's publishes under its own rule: publishing
//! (the remote then the local origin moved, a remote moved by someone else onto a commit that contains expected,
//! nothing to publish, refused pushes, a remote already past the squash with no intent), catch_up (a remote behind,
//! absent or diverged judged, and caught up), batch (a re-squashed member kept and the other deleted, and a repeat
//! after the first squash's cleanup), kills (a publish killed between its two steps, with its worker), and no_push
//! (push off, cleanup after interruption, moved local origin, and push-on outcomes), and repeats (mixed push settings
//! across interruptions), status (the landing status read after a publish killed inside its push, and with no publish
//! in progress), and evidence (publish_with_push_judged_recorded refused without the rule's evidence, published with its records
//! pushed, and a moved remote taken in with its records or not taken in without them), each in a throwaway local and
//! bare remote; plain_git is the fixture's plain git, and require_none, require_evidence_done and require_publish_done
//! the empty rule and its Done answers. kills, and the killed cases in repeats and status, run on unix only.

#[path = "publish_zit/batch.rs"]
mod batch;
#[path = "publish_zit/catch_up.rs"]
mod catch_up;
#[cfg(unix)]
#[path = "publish_zit/recorded.rs"]
mod recorded;
#[cfg(unix)]
#[path = "support/push_close_lock.rs"]
mod push_close_lock;
#[path = "publish_zit/evidence.rs"]
mod evidence;
#[path = "publish_zit/fixture.rs"]
mod fixture;
#[path = "support/guarded_origin.rs"]
mod guarded_origin_support;
#[cfg(unix)]
#[path = "support/hold_origin_land.rs"]
mod hold_origin_land;
#[cfg(unix)]
#[path = "support/install_stub.rs"]
mod install_stub;
#[path = "support/non_bare_origin.rs"]
mod non_bare_origin;
#[path = "support/repo_snapshot.rs"]
mod repo_snapshot;
#[path = "support/snapshot.rs"]
mod snapshot;
#[path = "publish_zit/guarded_origin.rs"]
mod guarded_origin;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
#[path = "publish_zit/kills.rs"]
mod kills;
#[path = "publish_zit/no_push.rs"]
mod no_push;
#[path = "support/plain_git/mod.rs"]
mod plain_git;
#[path = "support/require_evidence_done.rs"]
mod require_evidence_done;
#[path = "support/require_none.rs"]
mod require_none;
#[path = "support/require_publish_done.rs"]
mod require_publish_done;
#[path = "publish_zit/publishing.rs"]
mod publishing;
#[path = "publish_zit/repeats.rs"]
mod repeats;
#[path = "publish_zit/status.rs"]
mod status;
