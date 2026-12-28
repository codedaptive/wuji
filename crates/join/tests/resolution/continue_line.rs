// codechi:test zit
use super::*;
use wuji_api::{FileSystem, GitRepo};
use wuji_types::{parse_json, write_json_string, JsonValue};

fn json(value: &JsonValue) -> String {
    match value {
        JsonValue::Null => "null".into(),
        JsonValue::Bool(value) => value.to_string(),
        JsonValue::Number(value) => value.to_string(),
        JsonValue::OtherNumber(text) => text.clone(),
        JsonValue::String(value) => { let mut out = String::new(); write_json_string(&mut out, value); out }
        JsonValue::Array(values) => format!("[{}]", values.iter().map(json).collect::<Vec<_>>().join(",")),
        JsonValue::Object(values) => format!("{{{}}}", values.iter().map(|(key, value)| {
            let mut name = String::new(); write_json_string(&mut name, key); format!("{name}:{}", json(value))
        }).collect::<Vec<_>>().join(",")),
    }
}

struct Bridge {
    paused: Paused,
    partner_one: Oid,
    partner_two: Oid,
}

impl Bridge {
    fn new(conflict_again: bool) -> Self {
        let f = Fixture::new();
        let who = author("Author", "1700000000 +0000");
        let line_second: &[u8] = if conflict_again { b"request second\n" } else { b"base second\n" };
        let zone_second: &[u8] = if conflict_again { b"zone second\n" } else { b"base second\n" };
        let base = f.commit(&f.tree(&[("conflict", b"base\n"), ("second", b"base second\n")]), &[], "base\n", &who);
        let bad = f.commit(&f.tree(&[("conflict", b"request\n"), ("second", b"base second\n")]), std::slice::from_ref(&base), "paused\n", &who);
        let line = f.commit(&f.tree(&[("conflict", b"request\n"), ("second", line_second), ("line", b"line\n")]), std::slice::from_ref(&bad), "line\n", &who);
        let partner_one = f.commit(&f.tree(&[("conflict", b"base\n"), ("second", b"base second\n"), ("partner", b"one\n")]), std::slice::from_ref(&base), "partner one\n", &who);
        let partner_two = f.commit(&f.tree(&[("conflict", b"base\n"), ("second", b"base second\n"), ("partner", b"two\n")]), std::slice::from_ref(&partner_one), "partner two\n", &who);
        let bridge = f.commit(&f.tree(&[("conflict", b"request\n"), ("second", line_second), ("line", b"line\n")]), &[line.clone(), partner_two.clone()], "bridge\n", &who);
        let tip = f.commit(&f.tree(&[("conflict", b"request\n"), ("second", line_second), ("line", b"line\n"), ("last", b"last\n")]), std::slice::from_ref(&bridge), "last\n", &who);
        let zone = f.commit(&f.tree(&[("conflict", b"zone\n"), ("second", zone_second)]), std::slice::from_ref(&base), "zone\n", &who);
        join_refs(&f, &zone, &tip);
        assert!(matches!(f.join(REQUEST_REF, ACTOR).unwrap(), JoinAnswer::Conflicted { commit, .. } if commit == bad));
        let paused = Paused { f, path: "conflict".into(), base, bad, tip, zone, extras: vec![line, bridge] };
        Self { paused, partner_one, partner_two }
    }

    fn legacy_state(&self, off_line: bool) {
        let r = &self.paused;
        let JsonValue::Object(mut members) = parse_json(&r.state_text()).unwrap() else { panic!("state is not an object") };
        let remaining = vec![r.extras[0].clone(), self.partner_one.clone(), self.partner_two.clone(), r.extras[1].clone(), r.tip.clone()];
        for (key, value) in &mut members {
            if key == "remaining" {
                *value = JsonValue::Array(remaining.iter().map(|id| JsonValue::String(id.to_string())).collect());
            }
            if key == "commit" && off_line { *value = JsonValue::String(self.partner_two.to_string()); }
        }
        r.f.files_write(&r.state_path(), format!("{}\n", json(&JsonValue::Object(members))).as_bytes());
    }
}

#[test]
fn resolve_continues_a_legacy_bridge_pause() {
    let b = Bridge::new(false);
    let r = &b.paused;
    b.legacy_state(false);
    let caller = r.f.tree(&[("conflict", b"resolved\n")]);
    assert!(matches!(r.resolve(&caller).unwrap(), JoinAnswer::FilesWritten { commit, .. } if commit == r.bad));
    r.f.write("conflict", b"resolved\n");
    let JoinAnswer::Rebased { from, to, not_replayed, .. } = r.resolve(&caller).unwrap() else { panic!("expected rebase") };
    assert_eq!(from, r.tip);
    assert_eq!(not_replayed, vec![b.partner_one.clone(), b.partner_two.clone()]);
    assert_eq!(r.f.git_ref(REQUEST_REF), Some(to.clone()));
    let last = r.f.git.commit_info(&to).unwrap();
    assert_eq!(last.message, "last\n");
    let bridge = r.f.git.commit_info(&last.parents[0]).unwrap();
    assert_eq!(bridge.message, "bridge\n");
    assert_eq!(bridge.parents[1], b.partner_two);
    let line = r.f.git.commit_info(&bridge.parents[0]).unwrap();
    assert_eq!(line.message, "line\n");
    let resolved = r.f.git.commit_info(&line.parents[0]).unwrap();
    assert_eq!(resolved.message, "paused\n");
    assert_eq!(resolved.parents, vec![r.zone.clone()]);
    let store = r.f.git.common_dir().unwrap().join("wuji/resolutions");
    let entries = r.f.files.list(&store).unwrap().unwrap();
    assert_eq!(entries.len(), 1);
    let key = format!("{}-{}-{}", r.f.blob_id(&r.base, "conflict").unwrap(), r.f.blob_id(&r.zone, "conflict").unwrap(), r.f.blob_id(&r.bad, "conflict").unwrap());
    assert!(r.f.files_read(&store.join(key)).is_some());
}

#[test]
fn resolve_pauses_again_after_a_legacy_bridge_pause() {
    let b = Bridge::new(true);
    let r = &b.paused;
    b.legacy_state(false);
    let caller = r.f.tree(&[("conflict", b"resolved\n")]);
    assert!(matches!(r.resolve(&caller).unwrap(), JoinAnswer::FilesWritten { commit, .. } if commit == r.bad));
    r.f.write("conflict", b"resolved\n");
    let JoinAnswer::Conflicted { commit, files, not_replayed, .. } = r.resolve(&caller).unwrap() else { panic!("expected another pause") };
    assert_eq!(commit, r.extras[0]);
    assert_eq!(files, vec![PathBuf::from("second")]);
    assert_eq!(not_replayed, vec![b.partner_one.clone(), b.partner_two.clone()]);
    let JsonValue::Object(members) = parse_json(&r.state_text()).unwrap() else { panic!("state is not an object") };
    let remaining = members.iter().find(|(key, _)| key == "remaining").map(|(_, value)| value).unwrap();
    assert_eq!(remaining, &JsonValue::Array(vec![JsonValue::String(r.extras[1].to_string()), JsonValue::String(r.tip.to_string())]));
}

#[test]
fn resolve_refuses_a_legacy_partner_pause_without_effects() {
    let b = Bridge::new(false);
    let r = &b.paused;
    b.legacy_state(true);
    let caller = r.f.tree(&[("conflict", b"resolved\n")]);
    assert!(matches!(r.resolve(&caller).unwrap(), JoinAnswer::FilesWritten { .. }));
    r.f.write("conflict", b"resolved\n");
    let state = r.state_text();
    let files = [r.f.read("conflict"), r.f.read("line"), r.f.read("last"), r.f.read("local-only")];
    let records = r.log();
    assert!(matches!(r.resolve(&caller), Err(JoinRunError::Replay(JoinError::PausedOffLine { paused, tip })) if paused == b.partner_two && tip == r.tip));
    assert_eq!(r.f.git_ref(REQUEST_REF), Some(r.tip.clone()));
    assert_eq!(r.log(), records);
    assert_eq!(r.state_text(), state);
    assert_eq!([r.f.read("conflict"), r.f.read("line"), r.f.read("last"), r.f.read("local-only")], files);
}
