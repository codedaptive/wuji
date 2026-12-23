use crate::config::Config;
use crate::report::{ExitCode, Report, THE_REPEAT};

pub fn zone_set_refusal(zone: &str, config: &Config) -> Report {
    let names = config.zones.keys().cloned().collect::<Vec<_>>().join(", ");
    Report {
        verb: "zone".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!("zone {zone} is not in the Wuji config, whose zones are: {names}"),
            "nothing was written".to_string(),
        ],
        owner: Some("the zones in the Wuji config".to_string()),
        next: format!("{THE_REPEAT} --add"),
        fields: Vec::new(),
    }
}
