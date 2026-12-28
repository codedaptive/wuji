// codechi:test rit
use crate::{
    json::{check, Value},
    support::Fixture,
};
use std::{collections::BTreeMap, fs};
use wuji_api::GitRepo;
use wuji_types::{parse_json, JsonValue};

fn config(f: &Fixture) -> BTreeMap<String, JsonValue> {
    let text = fs::read_to_string(f.common.join("wuji/config.json")).unwrap();
    let JsonValue::Object(fields) = parse_json(&text).unwrap() else {
        panic!("config must be a JSON object");
    };
    fields.into_iter().collect()
}

#[test]
fn zone_set_and_folder_refresh_preserve_config_then_apply_the_new_paths() {
    let f = Fixture::plain();
    let held = parse_json(r#"{"land":["approval"],"publish":["ccjin-proven"]}"#).unwrap();
    let mut initial = config(&f);
    initial.insert("evidence".into(), held.clone());
    let mut text = String::new();
    wuji_types::write_json_value(&mut text, &JsonValue::Object(initial.into_iter().collect()));
    fs::write(f.common.join("wuji/config.json"), text).unwrap();
    let run = |words: &[&str], exit, outcome| {
        let mut command = f.command(f.git.repo(), &["--json", "--actor", "zone-set-rit"]);
        check(command.args(words).output().unwrap(), words[0], exit, outcome)
    };
    run(
        &[
            "init", "--", "--replace", "--origin", "main", "--integration", "staging",
            "--remote", "upstream", "--zone", "core=src", "--zone", "other=sub",
            "--root-file", "root.txt", "--build-dir", "artifacts/", "--cap-bytes", "1048576",
            "--floor-bytes", "123", "--receipts", "validation/jin/**", "--receipts", "*.receipt",
            "--save-refuse", "secret",
        ],
        0,
        "replaced",
    );
    let mut expected = config(&f);
    assert_eq!(expected["evidence"], held);
    assert_eq!(expected["floor_bytes"], JsonValue::Number(123));
    assert_eq!(expected["receipts"], parse_json(r#"["validation/jin/**","*.receipt"]"#).unwrap());
    let zone = f.root.join("zone-core");
    let zone_path = zone.to_str().unwrap();
    run(&["folder", "zone", "core", zone_path, "--start", f.base.as_str()], 0, "made");
    assert_eq!(fs::read(zone.join("src/file")).unwrap(), b"base\n");
    assert!(!zone.join("sub/keep").exists());

    let set = run(&["zone", "set", "core=sub", "--root-files-none"], 0, "set");
    assert_eq!(set.text("zone"), "core");
    assert!(!set.flag("added"));
    assert_eq!(set.object("paths"), &[
        ("old".into(), Value::Texts(vec!["src".into()])),
        ("new".into(), Value::Texts(vec!["sub".into()])),
    ]);
    expected.insert(
        "zones".into(),
        parse_json(r#"{"core":{"paths":["sub"]},"other":{"paths":["sub"]}}"#).unwrap(),
    );
    expected.insert("root_files".into(), JsonValue::Array(vec![]));
    assert_eq!(config(&f), expected);
    assert_eq!(fs::read(zone.join("src/file")).unwrap(), b"base\n");
    assert!(!zone.join("sub/keep").exists());

    let config_path = f.common.join("wuji/config.json");
    let before = fs::read(&config_path).unwrap();
    let again = run(&["zone", "set", "core=sub"], 0, "already-set");
    assert!(again.is_null("root_files"));
    assert_eq!(fs::read(&config_path).unwrap(), before);

    let refresh = run(&["folder", "refresh", zone_path], 0, "refreshed");
    assert!(refresh.flag("paths_changed"));
    assert_eq!(refresh.strings("paths"), &["sub"]);
    assert_eq!(fs::read(zone.join("sub/keep")).unwrap(), b"keep\n");
    assert!(!zone.join("src/file").exists());
    assert_eq!(config(&f), expected);

    run(&["zone", "set", "third=src"], 3, "refused");
    assert_eq!(fs::read(&config_path).unwrap(), before);
    let added = run(
        &["zone", "set", "third=src", "--add", "--root-file", "root.txt"],
        0,
        "set",
    );
    assert_eq!(added.text("zone"), "third");
    assert!(added.flag("added"));
    assert_eq!(added.object("paths"), &[
        ("old".into(), Value::Null),
        ("new".into(), Value::Texts(vec!["src".into()])),
    ]);
    expected.insert(
        "zones".into(),
        parse_json(r#"{"core":{"paths":["sub"]},"other":{"paths":["sub"]},"third":{"paths":["src"]}}"#).unwrap(),
    );
    expected.insert("root_files".into(), parse_json(r#"["root.txt"]"#).unwrap());
    assert_eq!(config(&f), expected);
}
