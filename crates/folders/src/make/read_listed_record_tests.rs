// codechi:test zut
use std::path::Path;

use system_memory::Memory;
use wuji_api::FileSystem;
use wuji_types::{CheckoutRecord, FolderKind, FolderRecord, ListedRecord, Oid};

use super::read_listed_record;

const CHECKOUT: &str = r#"{"kind":"checkout","branch":"refs/heads/fix-a","parent":"refs/heads/topic","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","paths":["kit/zone"],"actor":"agent-a","volume":"7"}
"#;
const ZONE: &str = r#"{"kind":"zone","zone":"red","request":null,"base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["kit/zone"],"needed_paths":[],"parent":null}
"#;

#[test]
fn read_listed_record_cases() {
    let base = Oid::parse(&"a".repeat(40)).unwrap();
    let checkout = ListedRecord::Checkout(CheckoutRecord {
        branch: "refs/heads/fix-a".to_string(),
        parent: "refs/heads/topic".to_string(),
        base: base.clone(),
        paths: vec!["kit/zone".to_string()],
        actor: "agent-a".to_string(),
    });
    let zone = ListedRecord::Folder(FolderRecord {
        kind: FolderKind::Zone,
        zone: "red".to_string(),
        request: None,
        base,
        work_order_paths: vec!["kit/zone".to_string()],
        needed_paths: vec![],
        parent: None,
    });
    for (case, text, expected) in [
        ("checkout", Some(CHECKOUT), Some((checkout, Some(7)))),
        ("zone without a volume", Some(ZONE), Some((zone, None))),
        ("no record", None, None),
    ] {
        let fs = Memory::new();
        if let Some(text) = text {
            fs.write_whole(Path::new("/admin/wuji-folder.json"), text.as_bytes()).unwrap();
        }
        assert_eq!(read_listed_record(&fs, Path::new("/admin")).unwrap(), expected, "{case}");
    }
}
