// codechi:test zut
use verbs::report::ExitCode;
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid};

use super::checkout_with_refusal;
use crate::args::parse_args;

fn base() -> Oid {
    Oid::parse(&"a".repeat(40)).unwrap()
}

fn checkout() -> ListedRecord {
    ListedRecord::Checkout(CheckoutRecord {
        branch: "refs/heads/work-a".to_string(),
        parent: "refs/heads/main".to_string(),
        base: base(),
        paths: vec!["src".to_string()],
        actor: "ops".to_string(),
    })
}

fn request() -> ListedRecord {
    ListedRecord::Folder(FolderRecord {
        kind: FolderKind::Request,
        zone: "core".to_string(),
        request: Some("fix-1".to_string()),
        base: base(),
        work_order_paths: Vec::new(),
        needed_paths: Vec::new(),
        parent: None,
    })
}

#[test]
fn partners_are_a_usage_error_in_a_checkout_only() {
    let rows: [(&[&str], ListedRecord, bool); 6] = [
        (&["join", "--with", "web"], checkout(), true),
        (&["join", "--with=web/fix-2"], checkout(), true),
        (&["join"], checkout(), false),
        (&["join", "--", "--with"], checkout(), false),
        (&["save", "--with"], checkout(), false),
        (&["join", "--with", "web"], request(), false),
    ];
    for (words, record, refused) in rows {
        let argv: Vec<String> = words.iter().map(ToString::to_string).collect();
        let answer = checkout_with_refusal(&parse_args(&argv).unwrap(), &record);
        assert_eq!(answer.is_some(), refused, "{words:?} in {record:?}");
        if let Some(report) = answer {
            assert_eq!((report.exit, report.outcome.as_str()), (ExitCode::Usage, "usage"), "{words:?}");
            assert_eq!(report.lines[0], "a checkout has no partners; --with is not a checkout verb", "{words:?}");
        }
    }
}
