//! The MOOT-aware mode (SPEC-cli 01, "The MOOT-aware mode"): whether it is on for a run (moot_on), the events an
//! answer carries (moot_kinds, each named by moot_kind_word), the paths and closed intents a record names
//! (moot_paths, closed_ops), the record itself (moot_record, from RecordParts and MootFacts), the arguments mootx01
//! is started with (moot_args) and the files mootx01 may be on PATH (mootx01_candidates). What the run leaves for
//! it: RUN_FACTS (set by shell::run_in from facts_from_context, whose zone and request fall back to
//! args_zone_request), RECOVERED (filled by the lock helpers through note_recovered) and NOTED_PATHS (filled by
//! run_overlap through note_paths). entry::main_entry calls hand_to_moot once the answer is written; it finds
//! mootx01 (find_mootx01) and starts it without waiting (start_mootx01), reading the common dir by files alone
//! (find_common_dir, through common_dir_from) when the run left none. find_common_dir is also the savings record's
//! `repo` (savings_record::record_savings), so both records name a repository the same way.

mod args_zone_request;
mod closed_ops;
mod common_dir_from;
mod facts_from_context;
mod find_common_dir;
mod find_mootx01;
mod hand_to_moot;
mod moot_args;
mod moot_facts;
mod moot_kind;
mod moot_kind_word;
mod moot_kinds;
mod moot_on;
mod moot_paths;
mod moot_record;
mod mootx01_candidates;
mod note_paths;
mod note_recovered;
mod noted_paths;
mod record_parts;
mod recovered;
mod report_field;
mod run_facts;
mod start_mootx01;

#[cfg(test)]
mod args_zone_request_tests;
#[cfg(test)]
mod closed_ops_tests;
#[cfg(test)]
mod common_dir_from_tests;
#[cfg(test)]
mod facts_from_context_tests;
#[cfg(test)]
mod moot_args_tests;
#[cfg(test)]
mod moot_kind_word_tests;
#[cfg(test)]
mod moot_kinds_tests;
#[cfg(test)]
mod moot_on_tests;
#[cfg(test)]
mod moot_paths_tests;
#[cfg(test)]
mod moot_record_tests;
#[cfg(test)]
mod mootx01_candidates_tests;
#[cfg(test)]
mod report_field_tests;

pub(crate) use args_zone_request::args_zone_request;
pub(crate) use closed_ops::closed_ops;
pub(crate) use facts_from_context::facts_from_context;
pub(crate) use find_mootx01::find_mootx01;
pub(crate) use hand_to_moot::hand_to_moot;
pub(crate) use moot_args::moot_args;
pub(crate) use moot_facts::MootFacts;
pub(crate) use moot_kind::MootKind;
pub(crate) use moot_kind_word::moot_kind_word;
pub(crate) use moot_kinds::moot_kinds;
pub(crate) use moot_on::moot_on;
pub(crate) use moot_paths::moot_paths;
pub(crate) use moot_record::moot_record;
pub(crate) use mootx01_candidates::mootx01_candidates;
pub(crate) use note_paths::note_paths;
pub(crate) use note_recovered::note_recovered;
pub(crate) use noted_paths::NOTED_PATHS;
pub(crate) use record_parts::RecordParts;
pub(crate) use recovered::RECOVERED;
pub(crate) use run_facts::RUN_FACTS;
pub(crate) use start_mootx01::start_mootx01;
use common_dir_from::common_dir_from;
pub(crate) use find_common_dir::find_common_dir;
use report_field::report_field;
