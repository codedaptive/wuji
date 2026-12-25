//! The chain an `ccwuji guard` report names: guard.json's chain folder and the chain files no hook of Wuji's runs, on
//! status's report and install's.

use wuji_types::GuardChainState;

use verbs::report::{next_word, ExitCode, OutValue, Report};

/// `report` with fields "chain" (the chain, or null) and "chain_unrun" (each unrun name, [] when none) appended. With a
/// chain, the lines gain "chain <chain>", then "no hook of Wuji's runs <chain>/<name>" for each unrun name; when one
/// is unrun and the report is Done, next becomes `ccwuji guard install --actor <name> --chain <chain>`, the install
/// that writes those hooks, the chain going in through report::next_word (one shell word in plain, raw in --json;
/// the lines show it raw).
pub fn with_chain(mut report: Report, state: &GuardChainState) -> Report {
    report.fields.push(("chain".to_string(), state.chain.clone().map_or(OutValue::Null, OutValue::Text)));
    report.fields.push(("chain_unrun".to_string(), OutValue::Texts(state.unrun.clone())));
    let Some(chain) = &state.chain else {
        return report;
    };
    report.lines.push(format!("chain {chain}"));
    report.lines.extend(state.unrun.iter().map(|name| format!("no hook of Wuji's runs {chain}/{name}")));
    if !state.unrun.is_empty() && report.exit == ExitCode::Done {
        report.next = format!("ccwuji guard install --actor <name> --chain {}", next_word(chain));
    }
    report
}
