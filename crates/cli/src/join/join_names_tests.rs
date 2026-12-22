// codechi:test rit
//! join_names: a join line's `--with` partners, join's usage report naming what was refused, or the refusal of a
//! partner zone the config does not name.
//! Unit tests: join_names over a request folder's context; unknown_zone_report builds the expected refusal.

use ::join::PartnerName;
use folders::FolderKind;

use super::join_names;
use super::request_run_for_tests::context;
use crate::config::ZoneConfig;
use crate::folder::unknown_zone_report;
use crate::report::{ExitCode, Report};

const JOIN_USAGE: &str = "ccwuji join [--with <zone>|<zone>/<request>]... [--key <operation key>] [--json]";

/// Words, and the partners read or the refusal expected.
type Row = (&'static [&'static str], Result<Vec<PartnerName>, Refusal>);

/// Join's usage report naming a word, or the unknown_zone_report, under join's verb, for a zone.
enum Refusal {
    Usage(&'static str),
    UnknownZone(&'static str),
}

fn name(zone: &str, request: Option<&str>) -> PartnerName {
    PartnerName { zone: zone.to_string(), request: request.map(str::to_string) }
}

#[test]
fn join_names_cases() {
    // The folder's zone is core and the config names web and api; the first partner, in the order
    // given, whose zone the config does not name is refused, a request by its zone.
    use Refusal::{UnknownZone, Usage};
    let rows: Vec<Row> = vec![
        (&[], Ok(vec![])),
        (&["--with", "web/r2", "--with", "api"], Ok(vec![name("web", Some("r2")), name("api", None)])),
        (&["now"], Err(Usage("now"))),
        (&["--with", "core"], Err(Usage("--with core"))),
        (&["--with", "core/x"], Err(Usage("--with core/x"))),
        (&["--with", "web", "--with", "web/r2"], Err(Usage("--with web/r2"))),
        (&["--with", "nowhere"], Err(UnknownZone("nowhere"))),
        (&["--with", "web", "--with", "elsewhere/r3", "--with", "nowhere"], Err(UnknownZone("elsewhere"))),
    ];
    for (words, expected) in rows {
        let context = known_zones(context(FolderKind::Request, words.iter().map(ToString::to_string).collect()));
        match expected {
            Ok(names) => assert_eq!(join_names(&context), Ok(names), "{words:?}"),
            Err(UnknownZone(zone)) => {
                let config = context.config.as_ref().expect("the test context has a config");
                let expected = Report { verb: "join".to_string(), ..unknown_zone_report(zone, config) };
                assert_eq!(join_names(&context), Err(expected), "{words:?}");
            }
            Err(Usage(token)) => {
                let report = join_names(&context).expect_err(&format!("expected usage for {words:?}"));
                assert_eq!(report.exit, ExitCode::Usage, "{words:?}");
                assert_eq!(report.verb, "join", "{words:?}");
                assert!(report.lines[0].contains(token), "{words:?}: {:?} does not name {token:?}", report.lines[0]);
                assert_eq!(report.next, JOIN_USAGE, "{words:?}");
            }
        }
    }
}

/// The context with web and api in its config's zones.
fn known_zones(mut context: crate::shell::ShellContext) -> crate::shell::ShellContext {
    let config = context.config.as_mut().expect("the test context has a config");
    for zone in ["web", "api"] {
        config.zones.insert(zone.to_string(), ZoneConfig { paths: vec![zone.to_string()] });
    }
    context
}

