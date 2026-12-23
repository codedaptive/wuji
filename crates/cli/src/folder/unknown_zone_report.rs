//! The refusal of a `ccwuji folder` sub-verb whose zone the config does not name: zone and request name it on their
//! line, refresh reads it from the zone folder's record.

use crate::config::Config;
use crate::report::{next_word, ExitCode, Report};

pub fn unknown_zone_report(zone: &str, config: &Config) -> Report {
    let known: Vec<&str> = config.zones.keys().map(String::as_str).collect();
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!("zone {zone} is not in the Wuji config, whose zones are: {}", known.join(", ")),
            "nothing was made".to_string(),
        ],
        owner: Some("the zones in the Wuji config".to_string()),
        next: format!(
            "ccwuji zone set {}=<path>[,<path>...] --add --actor <name>, then repeat",
            next_word(zone)
        ),
        fields: Vec::new(),
    }
}
