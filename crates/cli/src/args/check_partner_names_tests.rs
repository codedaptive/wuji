// codechi:test rit
use wuji_types::PartnerName;

use super::check_partner_names;

fn name(zone: &str, request: Option<&str>) -> PartnerName {
    PartnerName { zone: zone.to_string(), request: request.map(str::to_string) }
}

#[test]
fn check_partner_names_cases() {
    let rows: Vec<(Vec<PartnerName>, Result<(), &str>)> = vec![
        (vec![], Ok(())),
        (vec![name("web", None), name("api", Some("r"))], Ok(())),
        (vec![name("core", None)], Err("core")),
        (vec![name("core", Some("r"))], Err("core")),
        (vec![name("web", None), name("web", None)], Err("web")),
        (vec![name("web", None), name("web", Some("r"))], Err("web")),
        (vec![name("web", Some("r")), name("web", None)], Err("web")),
        (vec![name("web", Some("r")), name("web", Some("s"))], Err("web")),
        (vec![name("web", None), name("web", Some("r")), name("core", None)], Err("web")),
        (vec![name("core", Some("r")), name("web", None), name("web", None)], Err("core")),
    ];
    for (names, expected) in rows {
        let actual = check_partner_names("core", &names);
        match expected {
            Ok(()) => assert_eq!(actual, Ok(()), "{names:?}"),
            Err(token) => {
                let reason = actual.expect_err(&format!("expected refusal for {names:?}"));
                assert!(reason.contains(token), "{names:?}: {reason:?} does not name {token:?}");
            }
        }
    }
}
