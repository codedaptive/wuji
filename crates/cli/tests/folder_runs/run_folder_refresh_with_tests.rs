// codechi:test rit
use std::{collections::BTreeMap, fs, path::PathBuf};
use crate::{json, support::{fixture_partners::Partners, raw, write, write_fixture_config, Config, ZoneConfig}};
use gitio::Git;
use wuji_api::{GitFolder, GitObjects, GitRepo};

#[test]
fn adr47_refresh_with_and_back() {
    let f = Partners::new();
    let zone = f.repo.path.join("zone-folder");
    let path = zone.to_str().unwrap();
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "zone", "core", path]), "folder", 0, "made");
    let before = f.zone();
    let out = f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "refresh", path, "--with", "web"]);
    let report = json::read(out, "folder", 0);
    let merge = report.text("merge");
    let [json::Value::Object(partner)] = report.items("partners") else { panic!("expected one partner") };
    for (key, value) in [("zone", "web"), ("tip", f.web.as_str())] {
        assert!(partner.contains(&(key.to_string(), json::Value::Text(value.to_string()))));
    }
    assert_eq!(fs::read(zone.join("web/w.txt")).unwrap(), b"web partner\n");
    assert_eq!(raw(&Git::new(&zone), &["symbolic-ref", "HEAD"]), b"refs/heads/zone/core\n");
    assert_eq!(f.zone(), before);
    let record_path = f.git.git_dir(&zone).unwrap().join("wuji-folder.json");
    let record = fs::read_to_string(&record_path).unwrap();
    assert!(record.contains(&format!("\"merge\":{{\"base\":\"{merge}\"")), "{record}");
    assert!(record.contains(&format!("web:{}", f.web)), "{record}");
    let index = raw(&Git::new(&zone), &["ls-files", "--stage"]);
    json::read(f.command(&zone, &["--json", "--actor", "harness", "commit-files", "web/w.txt"]), "commit-files", 3);
    assert_eq!(f.zone(), before);
    assert_eq!(raw(&Git::new(&zone), &["ls-files", "--stage"]), index);
    json::read(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "refresh", path]), "folder", 0);
    assert!(!zone.join("web/w.txt").exists());
    assert!(!fs::read_to_string(record_path).unwrap().contains("\"merge\""));
    assert_eq!(f.zone(), before);
}

#[test]
fn adr47_refresh_finishes_record_before_move() {
    let f = Partners::new();
    let zone = f.repo.path.join("zone-folder");
    let path = zone.to_str().unwrap();
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "zone", "core", path]), "folder", 0, "made");
    let record_path = f.git.git_dir(&zone).unwrap().join("wuji-folder.json");
    let record = fs::read_to_string(&record_path).unwrap();
    let record = record.trim_end().strip_suffix('}').unwrap();
    let tree = f.git.commit_info(&f.web).unwrap().tree;
    let merge = crate::support::oid(&raw(&f.git, &["commit-tree", tree.as_str(), "-p", f.base.as_str(), "-p", f.web.as_str(), "-m", "partner merge"]));
    fs::write(&record_path, format!("{record},\"merge\":{{\"base\":\"{merge}\",\"partners\":[\"web:{}\"]}}}}\n", f.web)).unwrap();
    json::read(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "refresh", path]), "folder", 0);
    assert!(!fs::read_to_string(record_path).unwrap().contains("\"merge\""));
    assert_eq!(f.git.index_tree(&zone).unwrap(), f.git.commit_info(&f.zone()).unwrap().tree);
}

#[test]
fn adr47_refresh_with_lands_nested_partner_file() {
    let mut f = Partners::new();
    f.web = f.advance("refs/heads/zone/web", &[("shared/deep/file.txt", b"deep partner\n")]);
    write_fixture_config(f.git.repo(), &Config {
        origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
        zones: BTreeMap::from([
            ("core".into(), ZoneConfig { paths: vec!["src/core".into(), "shared/deep/file.txt".into(), "shared/mine/file.txt".into()] }),
            ("web".into(), ZoneConfig { paths: vec!["web".into()] }),
        ]), root_files: vec!["Cargo.toml".into()], build_dirs: vec![],
        cap_bytes: wuji_types::DEFAULT_SIZE_CAP, floor_bytes: 0, formatter: None,
    }).unwrap();
    let zone = f.repo.path.join("zone-folder");
    let path = zone.to_str().unwrap();
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "zone", "core", path]), "folder", 0, "made");
    let request = f.request.to_str().unwrap();
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "request", "core", "task", request, "--paths", "src/core", "shared/mine/file.txt"]), "folder", 0, "made");
    write(&zone, "src/core/c.txt", b"block the zone folder move\n");
    write(&f.request, "src/core/c.txt", b"core joined\n");
    write(&f.request, "shared/mine/file.txt", b"mine joined\n");
    let joined = json::check(f.command(&f.request, &["--json", "join"]), "join", 0, "joined");
    assert!(joined.lines().contains("not moved"));
    write(&zone, "src/core/c.txt", b"core base\n");
    assert_eq!(raw(&Git::new(&zone), &["diff", "--name-only"]), b"");
    assert_eq!(raw(&Git::new(&zone), &["ls-files", "--others", "--exclude-standard"]), b"");
    json::read(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "refresh", path, "--with", "web"]), "folder", 0);
    assert_eq!(fs::read(zone.join("shared/deep/file.txt")).unwrap(), b"deep partner\n");
    assert_eq!(fs::read(zone.join("shared/mine/file.txt")).unwrap(), b"mine joined\n");
    let cone = f.git.sparse_list(&zone).unwrap();
    for dir in ["shared/deep", "shared/mine"] {
        assert!(cone.contains(&PathBuf::from(dir)), "{dir}: {cone:?}");
    }
    assert!(!cone.contains(&PathBuf::from("shared/deep/file.txt")));
}

#[test]
fn adr47_refresh_request_partner_is_usage() {
    let f = Partners::new();
    let zone = f.repo.path.join("zone-folder");
    let path = zone.to_str().unwrap();
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "zone", "core", path]), "folder", 0, "made");
    json::read(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "refresh", path, "--with", "web/other"]), "folder", 2);
}
