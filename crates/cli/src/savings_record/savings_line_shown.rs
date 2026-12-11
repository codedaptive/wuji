//! Whether a plain answer prints its "[ccwuji] tokens saved" line.

/// The first that answers decides: the run's CCWUJI_TOKENS_SAVED (`env`), then the user config's savings_line
/// (`config`), then a CODETEAM_SESSION set and not empty (`session`, on); with none of them the line is off.
pub fn savings_line_shown(env: Option<bool>, config: Option<bool>, session: bool) -> bool {
    env.or(config).unwrap_or(session)
}
