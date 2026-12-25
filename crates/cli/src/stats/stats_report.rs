//! The report of `ccwuji stats`: its lines and --json members from what count_need_stats counted, when stats ran in
//! a repository, and the tokens-saved section. Pure; tested by stats_report_tests.

use wuji_types::write_json_string;

use super::{NeedStats, ZoneCounts};
use crate::report::{ExitCode, OutValue, Report};

/// Exit Done, outcome "counted", no owner. In a repository (`stats` given), lines: one per zone, then the total,
/// then one `<count> <path>` per path needed most, then `unreadable need lines: N` only when the needs log had lines
/// it could not read (SPEC-cli 05: those widenings are missing from the counts); --json: "zones", "total",
/// "unreadable" (always), "top_paths". Then the section's lines and its object as "tokens_saved". The next step
/// is the operator's (SPEC-cli 05: a read-only upkeep verb aims no next at an agent): one zone inside a
/// repository, another period outside one.
pub fn stats_report(stats: Option<&NeedStats>, section: (Vec<String>, OutValue)) -> Report {
    let (section_lines, tokens_saved) = section;
    let (mut lines, mut fields, next) = match stats {
        Some(stats) => (need_lines(stats), need_members(stats), "ccwuji stats --zone <zone> for one zone"),
        None => (Vec::new(), Vec::new(), "ccwuji stats --since <when> for another period"),
    };
    lines.extend(section_lines);
    fields.push(("tokens_saved".to_string(), tokens_saved));
    Report {
        verb: "stats".to_string(),
        exit: ExitCode::Done,
        outcome: "counted".to_string(),
        lines,
        owner: None,
        next: next.to_string(),
        fields,
    }
}

fn need_lines(stats: &NeedStats) -> Vec<String> {
    let mut lines: Vec<String> = stats.zones.iter().map(|(zone, counts)| counts_line(zone, counts)).collect();
    lines.push(counts_line("total", &stats.total));
    lines.extend(stats.top_paths.iter().map(|(path, count)| format!("{count} {path}")));
    if stats.unreadable > 0 {
        lines.push(format!("unreadable need lines: {}", stats.unreadable));
    }
    lines
}

fn need_members(stats: &NeedStats) -> Vec<(String, OutValue)> {
    vec![
        ("zones".to_string(), OutValue::Raw(stats.zones.iter().map(|(zone, counts)| zone_json(zone, counts)).collect())),
        ("total".to_string(), OutValue::Object(counts_members(&stats.total))),
        ("unreadable".to_string(), OutValue::Number(stats.unreadable)),
        (
            "top_paths".to_string(),
            OutValue::Raw(stats.top_paths.iter().map(|(path, count)| path_json(path, *count)).collect()),
        ),
    ]
}

fn counts_line(name: &str, counts: &ZoneCounts) -> String {
    format!(
        "{name}: requests {}, needs {}, gaps {}, requests that needed paths {}",
        counts.requests, counts.needs, counts.gaps, counts.requests_that_needed
    )
}

fn counts_members(counts: &ZoneCounts) -> Vec<(String, OutValue)> {
    vec![
        ("requests".to_string(), OutValue::Number(counts.requests)),
        ("needs".to_string(), OutValue::Number(counts.needs)),
        ("gaps".to_string(), OutValue::Number(counts.gaps)),
        ("requests_that_needed".to_string(), OutValue::Number(counts.requests_that_needed)),
    ]
}

fn zone_json(zone: &str, counts: &ZoneCounts) -> String {
    let mut out = String::from("{\"zone\":");
    write_json_string(&mut out, zone);
    out.push_str(&format!(
        ",\"requests\":{},\"needs\":{},\"gaps\":{},\"requests_that_needed\":{}}}",
        counts.requests, counts.needs, counts.gaps, counts.requests_that_needed
    ));
    out
}

fn path_json(path: &str, count: u64) -> String {
    let mut out = String::from("{\"path\":");
    write_json_string(&mut out, path);
    out.push_str(&format!(",\"count\":{count}}}"));
    out
}
