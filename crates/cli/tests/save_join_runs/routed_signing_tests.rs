// codechi:test rit
use std::{collections::BTreeMap, process::{Command, Output, Stdio}};

use crate::{json, support::{fixture_partners::Partners, raw, signing_config, write, write_fixture_rule, Config, Fixture, ZoneConfig, CHILD_ENV}};
use gitio::Git;
use wuji_api::GitRepo;

fn check_signing(output: Output, verb: &str) {
    let report = json::check(output, verb, 5, "signing-failed");
    assert_eq!(report.text("owner"), "whoever holds the signing key");
    let lines = report.strings("lines");
    let first = lines.iter().position(|line| line == "the commit could not be signed: commit.gpgSign is on in this repository's git config").unwrap();
    let one = lines.iter().position(|line| line == "output: fake signer: no secret key").unwrap();
    let two = lines.iter().position(|line| line == "output: fake signer: second line").unwrap();
    assert!(first < one && one < two, "{lines:?}");
}

fn refs(git: &Git) -> Vec<u8> {
    raw(git, &["for-each-ref", "--format=%(refname) %(objectname)"])
}

fn partner_command(f: &Partners, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ccwuji"))
        .current_dir(&f.repo.path).env_clear().envs(CHILD_ENV)
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("HOME", &f.repo.path).env("USERPROFILE", &f.repo.path)
        .env("TMPDIR", &f.tmp.0).env("TMP", &f.tmp.0).env("TEMP", &f.tmp.0)
        .env("GNUPGHOME", &f.tmp.0).env("CODETEAM_SESSION", "harness")
        .stdin(Stdio::null()).args(args).output().unwrap()
}

#[test]
fn routed_signing_undo_snapshot() {
    let f = Fixture::new();
    f.save_topic();
    f.write("src/unsaved", b"unsaved work\n");
    signing_config(&f.request, &f.tmp.0);
    let before = refs(&f.git);
    let output = f.command(&f.request, &["--json", "undo"]).env("GNUPGHOME", &f.tmp.0).output().unwrap();
    check_signing(output, "undo");
    assert_eq!(refs(&f.git), before);
}

#[test]
fn routed_signing_folder_refresh() {
    let f = Partners::new();
    let zone = f.repo.path.join("zone-folder");
    let path = zone.to_str().unwrap();
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "zone", "core", path]), "folder", 0, "made");
    signing_config(&f.repo.path, &f.tmp.0);
    let before = refs(&f.git);
    let output = partner_command(&f, &["--json", "--actor", "harness", "folder", "refresh", path, "--with", "web"]);
    check_signing(output, "folder");
    assert_eq!(refs(&f.git), before);
}

#[test]
fn routed_signing_folder_request() {
    let f = Partners::new();
    signing_config(&f.repo.path, &f.tmp.0);
    let before = refs(&f.git);
    let output = partner_command(&f, &["--json", "--actor", "harness", "folder", "request", "core", "task", f.request.to_str().unwrap(), "--paths", "src/core", "--with", "web"]);
    check_signing(output, "folder");
    assert_eq!(refs(&f.git), before);
    assert!(!f.request.exists());
}

#[test]
fn routed_signing_folder_release() {
    let f = Partners::new();
    let config = Config {
        origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
        zones: BTreeMap::from([
            ("core".into(), ZoneConfig { paths: vec!["src/core".into()] }),
            ("web".into(), ZoneConfig { paths: vec!["web".into()] }),
        ]),
        root_files: vec!["Cargo.toml".into(), "check.receipt".into()], build_dirs: vec![],
        cap_bytes: wuji_types::DEFAULT_SIZE_CAP, floor_bytes: 0, formatter: None,
    };
    write_fixture_rule(f.git.repo(), &config, &["--require-none", "--receipts", "check.receipt"]).unwrap();
    let base = f.advance("refs/heads/zone/core", &[("check.receipt", b"zone\n")]);
    raw(&f.git, &["update-ref", "refs/heads/zone/web", base.as_str()]);
    f.advance("refs/heads/zone/web", &[("web/w.txt", b"partner work\n"), ("check.receipt", b"partner\n")]);
    let path = f.request.to_str().unwrap();
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "request", "core", "task", path, "--paths", "src/core", "web", "--with", "web"]), "folder", 0, "made");
    write(&f.request, "check.receipt", b"request\n");
    write(&f.request, "src/core/own", b"own work\n");
    json::check(f.command(&f.request, &["--json", "save", "own work"]), "save", 0, "saved");
    signing_config(&f.repo.path, &f.tmp.0);
    let before = refs(&f.git);
    let output = partner_command(&f, &["--json", "--actor", "harness", "folder", "release", f.request.to_str().unwrap()]);
    check_signing(output, "folder");
    assert_eq!(refs(&f.git), before);
}
