// codechi:test zut
use super::read_evidence_rule;
use wuji_types::{EvidenceRule, HotfixRule};
use std::io;
use std::path::Path;
use system_memory::{Memory, Method};
use wuji_api::FileSystem;

#[test]
fn read_evidence_rule_reads_config_and_reports_read_errors() {
    let root = Path::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let rows: [(&str, Option<&[u8]>, bool, Result<(Option<EvidenceRule>, Option<HotfixRule>), &str>); 4] = [
        ("absent", None, false, Ok((None, None))),
        (
            "evidence",
            Some(br#"{"evidence":{"land":["approval"],"publish":["docs"],"hotfix":["urgent"]}}"#),
            false,
            Ok((
                Some(EvidenceRule { land: vec!["approval".into()], publish: vec!["docs".into()] }),
                Some(HotfixRule { names: vec!["urgent".into()] }),
            )),
        ),
        ("read failure", None, true, Err(if cfg!(windows) {
            r"cannot read C:\repo\wuji\config.json: denied"
        } else {
            "cannot read /repo/wuji/config.json: denied"
        })),
        (
            "invalid utf8",
            Some(b"\xff"),
            false,
            Err(if cfg!(windows) {
                r"cannot read C:\repo\wuji\config.json: stream did not contain valid UTF-8"
            } else {
                "cannot read /repo/wuji/config.json: stream did not contain valid UTF-8"
            }),
        ),
    ];
    for (name, contents, fail_read, expected) in rows {
        let fs = Memory::new();
        if let Some(bytes) = contents {
            fs.write_whole(&root.join("wuji/config.json"), bytes).unwrap();
        }
        if fail_read {
            fs.fail_once(Method::Read, io::Error::new(io::ErrorKind::PermissionDenied, "denied"));
        }
        assert_eq!(read_evidence_rule(&fs, root), expected.map_err(str::to_string), "{name}");
    }
}
