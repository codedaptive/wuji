//! ADR 0047/0048 RITs: binary verbs join the real Folders, Join, Snapshot, Land, Oplog and Gitio kits.
//! Every fixture owns disposable repositories; Git refs, trees and worktree indexes are independent oracles.
mod fixture;
mod join_with;
mod request_partner;
mod refresh;
mod release;
mod cone;
mod hotfix;
mod hotfix_no_push;
mod publish_in_origin;
mod after_hotfix;
mod after_on_merge;
