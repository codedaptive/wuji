//! Real CLI/Land/Folder/Oplog/Git interfaces.
//! Each case owns and removes its repository, worktrees and, where it has one, bare remote. No live service or team repository.
mod fixture;
mod batch;
mod resolution;
mod would_merge;
mod would_merge_with;
mod landing;
mod stopped;
mod evidence_add;
mod evidence_list;
mod evidence_land;
mod evidence_publish;
mod no_evidence_required;
mod no_integration;
// A signal: every test SIGKILLs the verb at testkit's #!/bin/sh git shim and reads the signal.
#[cfg(unix)]
mod killed;
