// codechi:test zut

use crate::BaseJoinAnswer;
use crate::Oid;
use crate::Partner;
use crate::PartnerFiles;
use crate::RequestBase;
use std::path::PathBuf;

const ONE: &str = "1111111111111111111111111111111111111111";
const TWO: &str = "2222222222222222222222222222222222222222";
const THREE: &str = "3333333333333333333333333333333333333333";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn web_partner() -> Partner {
    Partner { zone: "web".to_string(), request: None, tip: oid(TWO) }
}

fn nothing_to_join(base: &str, partners: Vec<Partner>) -> BaseJoinAnswer {
    BaseJoinAnswer::NothingToJoin { base: RequestBase { base: oid(base), partners } }
}

#[test]
fn nothing_to_join_carries_its_base() {
    let rows = [
        (
            "the same base",
            nothing_to_join(ONE, vec![web_partner()]),
            nothing_to_join(ONE, vec![web_partner()]),
            true,
        ),
        (
            "another base commit",
            nothing_to_join(ONE, vec![web_partner()]),
            nothing_to_join(THREE, vec![web_partner()]),
            false,
        ),
        (
            "other partners",
            nothing_to_join(ONE, vec![web_partner()]),
            nothing_to_join(ONE, vec![]),
            false,
        ),
        (
            "partners conflicted",
            nothing_to_join(ONE, vec![web_partner()]),
            BaseJoinAnswer::PartnersConflicted { zone: "web".to_string(), files: vec![PathBuf::from("a.txt")] },
            false,
        ),
    ];
    for (name, left, right, expected_equal) in rows {
        assert_eq!(left == right, expected_equal, "{name}");
    }
}

#[test]
fn partner_first_carries_its_partners() {
    let rows = [
        (
            "the same partners",
            BaseJoinAnswer::PartnerFirst { partners: vec![PartnerFiles { zone: "web".into(), request: Some("WO-web-1".into()), files: vec![PathBuf::from("a.txt")] }] },
            BaseJoinAnswer::PartnerFirst { partners: vec![PartnerFiles { zone: "web".into(), request: Some("WO-web-1".into()), files: vec![PathBuf::from("a.txt")] }] },
            true,
        ),
        (
            "other files",
            BaseJoinAnswer::PartnerFirst { partners: vec![PartnerFiles { zone: "web".into(), request: Some("WO-web-1".into()), files: vec![PathBuf::from("a.txt")] }] },
            BaseJoinAnswer::PartnerFirst { partners: vec![PartnerFiles { zone: "web".into(), request: Some("WO-web-1".into()), files: vec![PathBuf::from("b.txt")] }] },
            false,
        ),
        (
            "other request",
            BaseJoinAnswer::PartnerFirst { partners: vec![PartnerFiles { zone: "web".into(), request: None, files: vec![PathBuf::from("a.txt")] }] },
            BaseJoinAnswer::PartnerFirst { partners: vec![PartnerFiles { zone: "web".into(), request: Some("WO-web-1".into()), files: vec![PathBuf::from("a.txt")] }] },
            false,
        ),
        (
            "partners conflicted",
            BaseJoinAnswer::PartnerFirst { partners: vec![PartnerFiles { zone: "web".into(), request: Some("WO-web-1".into()), files: vec![PathBuf::from("a.txt")] }] },
            BaseJoinAnswer::PartnersConflicted { zone: "web".into(), files: vec![PathBuf::from("a.txt")] },
            false,
        ),
    ];
    for (name, left, right, expected_equal) in rows {
        assert_eq!(left == right, expected_equal, "{name}");
    }
}
