use super::squash_world::refs;
use super::support::{git_oid, git_out};
use crate::support::with_land_log;
use gitio::Git;
use land::bisect;
use std::path::Path;
use std::time::Duration;
use testkit::TestRepo;
use wuji_system::System;
use wuji_types::{BisectError, BisectReport, Oid, TestCommand};

pub const IDS: [&str; 5] = [
    "kzlymxnwovpuqtrssrtqupvowxnymlzk",
    "zzzzzzzzzzzzzzzzkkkkkkkkkkkkkkkk",
    "mmmmnnnnoooopppqqqqrrrrssssttttu",
    "kkkkllllmmmmnnnnoooopppprrrrssss",
    "ttttuuuuvvvvwwwwxxxxyyyyzzzzkkkk",
];

pub enum Third {
    Merge(&'static str),
    #[cfg_attr(not(unix), allow(dead_code))]
    PlainFastForward(&'static str),
}

pub struct History {
    pub repo: TestRepo,
    pub landings: Vec<Oid>,
    pub squash: Option<Oid>,
}

pub fn build(third: Third) -> History {
    let repo = TestRepo::new().unwrap();
    let path = repo.path.as_path();
    let mut landings = vec![
        commit(path, &[("check.sh", "exit 0\n"), ("zero.txt", "0\n")], "L0", None),
        commit(path, &[("one.txt", "1\n")], "L1", Some((IDS[0], "zone-one"))),
        commit(path, &[("two.txt", "2\n")], "L2", Some((IDS[1], "zone-two"))),
    ];
    let squash = match third {
        Third::Merge(script) => {
            run(path, &["checkout", "-q", "-b", "side"]);
            let squash = commit(path, &[("check.sh", script)], "S", Some((IDS[2], "zone-three")));
            run(path, &["checkout", "-q", "main"]);
            run(path, &["merge", "-q", "--no-ff", "-m", "Merge landing three", "side"]);
            landings.push(head(path));
            Some(squash)
        }
        Third::PlainFastForward(script) => {
            landings.push(commit(path, &[("check.sh", script)], "L3", None));
            None
        }
    };
    landings.push(commit(path, &[("four.txt", "4\n")], "L4", Some((IDS[3], "zone-four"))));
    landings.push(commit(path, &[("five.txt", "5\n")], "L5", Some((IDS[4], "zone-five"))));
    History { repo, landings, squash }
}

pub fn off_main(history: &History) -> Oid {
    let path = &history.repo.path;
    let parent = history.landings[1].as_str();
    let tree = run(path, &["rev-parse", &format!("{parent}^{{tree}}")]);
    git_oid(path, &["commit-tree", &tree, "-p", parent, "-m", "off main"], None)
}

pub fn check_script() -> TestCommand {
    TestCommand { program: "/bin/sh".into(), args: vec!["check.sh".into()] }
}

pub fn bisect_between(
    history: &History,
    last_pass: &Oid,
    failed: &Oid,
    command: &TestCommand,
) -> Result<BisectReport, BisectError> {
    let git = Git::new(&history.repo.path);
    let probe_root = std::env::temp_dir();
    with_land_log(&git, |log| {
        bisect(&git, log, &System, &probe_root, &refs(), last_pass, failed, command, Duration::from_secs(60))
    })
}

pub fn assert_clean(history: &History) {
    let path = &history.repo.path;
    let list = run(path, &["worktree", "list", "--porcelain"]);
    assert_eq!(list.lines().filter(|line| line.starts_with("worktree ")).count(), 1, "{list}");
    assert_eq!(run(path, &["for-each-ref", "refs/bisect"]), "");
    let bisect_files = std::fs::read_dir(path.join(".git"))
        .unwrap()
        .filter(|entry| entry.as_ref().unwrap().file_name().to_string_lossy().starts_with("BISECT_"))
        .count();
    assert_eq!(bisect_files, 0);
}

#[cfg(unix)]
pub fn assert_probes_removed(history: &History, report: &BisectReport) {
    assert!(!report.probes.is_empty());
    for probe in &report.probes {
        assert!(!probe.folder.exists(), "{} still exists", probe.folder.display());
    }
    assert_clean(history);
}

fn commit(path: &Path, files: &[(&str, &str)], subject: &str, trailers: Option<(&str, &str)>) -> Oid {
    for (name, text) in files {
        std::fs::write(path.join(name), text).unwrap();
        run(path, &["add", name]);
    }
    match trailers {
        Some((id, zone)) => {
            let block = format!("Wuji-Change-Id: {id}\nWuji-Zone: {zone}");
            run(path, &["commit", "-q", "-m", subject, "-m", &block])
        }
        None => run(path, &["commit", "-q", "-m", subject]),
    };
    head(path)
}

fn head(path: &Path) -> Oid {
    git_oid(path, &["rev-parse", "HEAD"], None)
}

fn run(path: &Path, args: &[&str]) -> String {
    String::from_utf8(git_out(path, args, None)).unwrap().trim().to_string()
}
