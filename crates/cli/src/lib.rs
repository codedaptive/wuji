//! cli: the shell of the binary (`ccwuji`): its entry, arguments, the per-repository config,
//! the folder and lock a verb runs with, the op key, the verbs, and the report every verb prints.
//! The crate exports `main_entry` only; everything else is crate-private.

mod absorb;
mod after_publish;
mod args;
mod back_out;
mod backup;
mod bisect;
mod commit_files;
mod config;
mod context;
mod disk;
mod entry;
mod evidence;
mod folder;
mod folder_records;
mod guard;
mod guard_hook;
mod help;
mod home;
mod init;
mod install;
mod integration_folder;
mod join;
mod json;
mod land;
mod landing;
mod local_valued_records;
#[cfg(test)]
mod local_valued_records_tests;
mod lock;
mod log;
mod moot;
mod need;
mod opkey;
mod overlap;
mod path;
mod promote;
mod publish;
mod publish_hotfix;
mod read_local_op_log;
mod read_local_valued_log;
mod report;
mod request_base;
mod rereview;
mod resolve;
mod restore;
mod save;
mod savings;
mod savings_record;
mod shell;
mod squash;
mod stats;
mod status;
mod sweep;
mod undo;
mod undo_reason;
mod uninit;
mod upkeep;
mod version;
mod with_guarded_origin;
mod with_op_log;
#[cfg(test)]
mod with_op_log_tests;
mod withdraw;
mod would_merge;
mod zone;
mod zone_folder_move;
mod zone_pause;

pub use entry::main_entry;

pub(crate) use args::{usage_report, UsageError};
pub(crate) use local_valued_records::local_valued_records;
pub(crate) use read_local_op_log::read_local_op_log;
pub(crate) use read_local_valued_log::read_local_valued_log;
pub(crate) use report::{failure_report, prints_nothing, render_json, render_plain};
pub(crate) use shell::run;
pub(crate) use with_guarded_origin::with_guarded_origin;
pub(crate) use with_op_log::with_op_log;
