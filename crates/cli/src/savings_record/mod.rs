//! savings_record: what the edge does with an answer that carries savings once its verb has run: it always appends
//! a line to the user's savings.jsonl (with the repository's common dir and CODETEAM_SESSION, each null when absent)
//! and, for plain output, decides whether the "[ccwuji] tokens saved" line is printed: CCWUJI_TOKENS_SAVED, then the
//! user config's savings_line, then the session, else off. The log and config live in the user's XDG folders. The
//! MOOT-aware mode's record reads its session and time through the same savings_session and rfc3339_utc.

mod append_savings_log;
mod record_savings;
mod rfc3339_utc;
mod savings_line_on;
mod savings_line_shown;
mod savings_log_line;
mod savings_session;
mod tokens_saved_env;
mod user_dir;

#[cfg(test)]
mod append_savings_log_tests;
#[cfg(test)]
mod record_savings_tests;
#[cfg(test)]
mod rfc3339_utc_tests;
#[cfg(test)]
mod savings_line_on_tests;
#[cfg(test)]
mod savings_line_shown_tests;
#[cfg(test)]
mod savings_log_line_tests;
#[cfg(test)]
mod savings_session_tests;
#[cfg(test)]
mod tokens_saved_env_tests;
#[cfg(test)]
mod user_dir_tests;

use append_savings_log::append_savings_log;
pub(crate) use record_savings::record_savings;
pub(crate) use rfc3339_utc::rfc3339_utc;
use savings_line_on::savings_line_on;
use savings_line_shown::savings_line_shown;
use savings_log_line::savings_log_line;
pub(crate) use savings_session::savings_session;
use tokens_saved_env::tokens_saved_env;
pub(crate) use user_dir::user_dir;
