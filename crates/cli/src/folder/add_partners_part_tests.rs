// codechi:test zut

use folders::RequestPartner;
use join::{AsZone, PartnerName};
use wuji_types::Oid;

use super::add_partners_part;
use crate::report::{ExitCode, OutValue, Report};

const TIP: &str = "abababababababababababababababababababab";

fn name(zone: &str, request: Option<&str>) -> PartnerName {
    PartnerName { zone: zone.to_string(), request: request.map(str::to_string) }
}

fn kept(zone: &str, request: Option<&str>) -> RequestPartner {
    RequestPartner { zone: zone.to_string(), request: request.map(str::to_string), tip: Oid::parse(TIP).expect("oid") }
}

fn gone() -> AsZone {
    AsZone { zone: "web".to_string(), request: "gone".to_string(), why: "joined or gone".to_string() }
}

fn made() -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: "made".to_string(),
        lines: vec!["made".to_string()],
        owner: None,
        next: String::new(),
        fields: vec![("paths".to_string(), OutValue::Texts(vec!["src".to_string()]))],
    }
}

fn text(value: &str) -> OutValue {
    OutValue::Text(value.to_string())
}

#[test]
fn add_partners_part_cases() {
    let as_zone_field = OutValue::List(vec![OutValue::Object(vec![
        ("zone".to_string(), text("web")),
        ("request".to_string(), text("gone")),
        ("why".to_string(), text("joined or gone")),
    ])]);
    type Row = (Vec<PartnerName>, Vec<RequestPartner>, Vec<AsZone>, Vec<String>, Vec<(String, OutValue)>);
    let rows: Vec<Row> = vec![
        (
            vec![name("web", None)],
            vec![kept("web", None)],
            vec![],
            vec![format!("partners: web at {TIP}")],
            vec![("partners".to_string(), OutValue::Raw(vec![format!("{{\"zone\":\"web\",\"tip\":\"{TIP}\"}}")]))],
        ),
        (
            vec![name("web", Some("other"))],
            vec![kept("web", Some("other"))],
            vec![],
            vec![format!("partners: web/other at {TIP}")],
            vec![(
                "partners".to_string(),
                OutValue::Raw(vec![format!("{{\"zone\":\"web\",\"request\":\"other\",\"tip\":\"{TIP}\"}}")]),
            )],
        ),
        (
            vec![name("web", Some("gone")), name("ui", None)],
            vec![],
            vec![gone()],
            vec![
                "partners: none".to_string(),
                "partner web/gone read as zone web's tip: joined or gone".to_string(),
                "already in zone core, not recorded as partners: ui".to_string(),
            ],
            vec![
                ("partners".to_string(), OutValue::Raw(vec![])),
                ("as_zone".to_string(), as_zone_field.clone()),
                ("partners_in_zone".to_string(), OutValue::Texts(vec!["ui".to_string()])),
            ],
        ),
        (
            vec![name("web", Some("gone")), name("web", Some("other"))],
            vec![],
            vec![gone()],
            vec![
                "partners: none".to_string(),
                "partner web/gone read as zone web's tip: joined or gone".to_string(),
                "already in zone core, not recorded as partners: web/other".to_string(),
            ],
            vec![
                ("partners".to_string(), OutValue::Raw(vec![])),
                ("as_zone".to_string(), as_zone_field),
                ("partners_in_zone".to_string(), OutValue::Texts(vec!["web/other".to_string()])),
            ],
        ),
    ];
    for (asked, recorded, as_zone, lines, fields) in rows {
        let mut report = made();
        let asked: Vec<_> = asked.into_iter().map(|name| crate::args::CutPartner { name, pin: None }).collect();
        add_partners_part(&mut report, "core", &asked, &recorded, &as_zone);
        let mut expected = made();
        expected.lines.extend(lines);
        expected.fields.extend(fields);
        assert_eq!(report, expected, "{asked:?}");
    }
}

#[test]
fn already_held_pin_reports_the_requested_commit() {
    let mut report = made();
    let pin = crate::args::CutPartner { name: name("web", None), pin: Some("abc1234".into()) };
    add_partners_part(&mut report, "core", &[pin], &[], &[]);
    assert_eq!(report.fields.last().unwrap().1, OutValue::Texts(vec!["web@abc1234".into()]));
}
