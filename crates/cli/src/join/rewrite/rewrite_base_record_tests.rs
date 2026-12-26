// codechi:test zut

use std::cell::RefCell;
use std::path::Path;

use verbs::context::FolderContext;
use verbs::report::{ExitCode, Holder};
use verbs::request_base::{FolderRecordsStandIn, StoredRecord};
use wuji_api::FolderRecords;
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, GitError, ListedRecord, Oid, RecordError, RecordedBase, RequestPartner};

use super::rewrite_base_record::rewrite_base_record;
use crate::shell::EntryOnlyFs;

#[derive(Debug)]
enum Lines {
    Exactly(Vec<&'static str>),
    LastMatching { before: Vec<&'static str>, start: &'static str, end: &'static str },
}

#[test]
fn rewrite_base_record_answers_each_arm() {
    let request = FolderRecord {
        kind: FolderKind::Request, zone: "zone".into(), request: Some("request".into()),
        base: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(),
        work_order_paths: vec![], needed_paths: vec![], parent: None,
    };
    let zone = FolderRecord { kind: FolderKind::Zone, request: None, ..request.clone() };
    let checkout = CheckoutRecord {
        branch: "refs/heads/work".into(), parent: "refs/heads/main".into(),
        base: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(), paths: vec![], actor: "work".into(),
    };
    let partner = RequestPartner {
        zone: "peer".into(), request: Some("other".into()),
        tip: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(),
    };
    let base = RecordedBase {
        base: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(), partners: vec![partner.clone()],
    };
    let equal_request = FolderRecord { base: base.base.clone(), ..request.clone() };
    let unreadable = || StoredRecord::Unreadable(RecordError { reason: "no key kind".into() });
    let rows = [
        ("read failed standing", unreadable(), false, true, None, None,
            Err((ExitCode::Failure, "failed", Lines::LastMatching {
                before: vec!["moved ref"],
                start: "the folder record of /f was not rewritten to base bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb and the folder did not move: ",
                end: "the folder record is not one Wuji writes: no key kind",
            }, None)), None),
        ("read failed gone", unreadable(), false, false, None, Some("finished"),
            Err((ExitCode::Refused, "folder-gone", Lines::Exactly(vec!["moved ref", "finished", "no folder at /f; nothing else changed"]), Some("whoever gave the folder"))), None),
        ("current equals base", StoredRecord::Folder(equal_request, vec![partner.clone()]), false, true, None, None,
            Ok(false), Some(("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", true))),
        ("request rewritten", StoredRecord::Folder(request.clone(), vec![]), false, true, None, None,
            Ok(true), Some(("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", true))),
        ("checkout rewritten", StoredRecord::Checkout(checkout.clone()), true, true, None, None,
            Ok(true), Some(("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", false))),
        ("rewrite folder gone", StoredRecord::Folder(request.clone(), vec![]), false, true,
            Some(GitError::no_folder(Path::new("/f"))), Some("finished"),
            Err((ExitCode::Refused, "folder-gone", Lines::Exactly(vec!["moved ref", "finished", "no folder at /f; nothing else changed"]), Some("whoever gave the folder"))),
            Some(("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", false))),
        ("rewrite zone refused", StoredRecord::Folder(zone, vec![]), false, true, None, None,
            Err((ExitCode::Failure, "failed", Lines::Exactly(vec!["moved ref", "the folder record of /f was not rewritten to base bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb and the folder did not move: /f is the zone folder of zone zone; nothing changed"]), Some("the zone's coordinator"))),
            Some(("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", false))),
    ];
    for (name, stored, is_checkout, stands, rewrite_failure, done, expected, stored_after) in rows {
        let records = FolderRecordsStandIn { stored: RefCell::new(stored), rewrite_failure };
        let fs = EntryOnlyFs { standing: if stands { vec!["/f".into()] } else { vec![] } };
        let record = if is_checkout { ListedRecord::Checkout(checkout.clone()) } else { ListedRecord::Folder(request.clone()) };
        let folder = FolderContext { toplevel: "/f".into(), git_dir: "/f/.git".into(), common: "/common".into(), record };
        let result = rewrite_base_record(&records, &fs, &folder, Holder::Request, "undo", &base, &["moved ref".into()], done);
        match (result, expected) {
            (Ok(actual), Ok(expected)) => assert_eq!(actual, expected, "{name}"),
            (Err(report), Err((exit, outcome, lines, owner))) => {
                assert_eq!(report.exit, exit, "{name}: exit");
                assert_eq!(report.outcome, outcome, "{name}: outcome");
                match lines {
                    Lines::Exactly(lines) => assert_eq!(report.lines, lines, "{name}: lines"),
                    Lines::LastMatching { before, start, end } => {
                        let (last, rest) = report.lines.split_last().unwrap();
                        assert_eq!(rest, before, "{name}: lines before the last");
                        assert!(last.starts_with(start) && last.ends_with(end), "{name}: last line {last:?}");
                    }
                }
                assert_eq!(report.owner.as_deref(), owner, "{name}: owner");
            }
            (actual, expected) => panic!("{name}: result {actual:?}, expected {expected:?}"),
        }
        if let Some((expected_base, has_partner)) = stored_after {
            if is_checkout {
                let saved = records.read_checkout_record(Path::new("/f/.git")).unwrap().unwrap();
                assert_eq!(saved.base.as_str(), expected_base, "{name}: stored checkout base");
            } else {
                let saved = records.read_recorded_base(Path::new("/f/.git")).unwrap().unwrap();
                assert_eq!(saved.base.as_str(), expected_base, "{name}: stored request base");
                let expected_partners = if has_partner {
                    vec![RequestPartner {
                        zone: "peer".into(), request: Some("other".into()),
                        tip: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap(),
                    }]
                } else { vec![] };
                assert_eq!(saved.partners, expected_partners, "{name}: stored partners");
            }
        }
    }
}
