//! cli: the shell of the binary (`ccwuji`): its entry, arguments, the per-repository config,
//! the folder and lock a verb runs with, the op key, the verbs, and the report every verb prints.
//! The crate exports `main_entry` only; everything else is crate-private.

mod absorb;
mod after_publish;
mod args;
mod back_out;
mod backup;
mod bisect;
mod checkout_words;
#[cfg(test)]
mod checkout_words_tests;
mod commit_files;
mod config_toml;
mod disk;
mod entry;
mod evidence;
mod folder;
mod folder_context_at;
mod guard;
mod guard_hook;
mod help;
mod home;
mod init;
mod install;
mod integration_folder;
mod join;
mod land;
mod landing;
mod local_valued_records;
#[cfg(test)]
mod local_valued_records_tests;
mod lock;
mod log;
mod moot;
mod need;
mod overlap;
mod path;
mod promote;
mod publish;
mod publish_hotfix;
mod push;
mod read_listed_record;
mod read_local_op_log;
mod read_local_valued_log;
mod record_for_verb;
#[cfg(test)]
mod record_for_verb_tests;
mod report;
mod request_base;
mod rereview;
mod resolve;
mod restore;
mod save;
mod save_push;
mod savings;
mod savings_record;
mod shell;
mod squash;
mod stats;
mod status;
mod sweep;
mod undo;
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

pub use entry::main_entry;

pub(crate) use checkout_words::checkout_words;
pub(crate) use folder_context_at::folder_context_at;
pub(crate) use local_valued_records::local_valued_records;
pub(crate) use read_listed_record::read_listed_record;
pub(crate) use read_local_op_log::read_local_op_log;
pub(crate) use read_local_valued_log::read_local_valued_log;
pub(crate) use record_for_verb::record_for_verb;
pub(crate) use report::{prints_nothing, render_json, render_plain};
pub(crate) use shell::run;
pub(crate) use with_guarded_origin::with_guarded_origin;
pub(crate) use with_op_log::with_op_log;
