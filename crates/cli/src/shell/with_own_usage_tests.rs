// codechi:test zut
use std::cell::Cell;
use std::path::{Path, PathBuf};

use verbs::args::{usage_report, UsageError};
use verbs::context::{ContextError, FolderContext};
use verbs::report::failure_report;
use wuji_types::{CheckoutRecord, ListedRecord, Oid};

use super::with_own_usage;

fn checkout(path: &Path) -> FolderContext {
    FolderContext {
        toplevel: path.to_path_buf(),
        git_dir: PathBuf::from("/r/.git/worktrees/a"),
        common: PathBuf::from("/r/.git"),
        record: ListedRecord::Checkout(CheckoutRecord {
            branch: "refs/heads/work-a".to_string(),
            parent: "refs/heads/main".to_string(),
            base: Oid::parse(&"a".repeat(40)).unwrap(),
            paths: vec!["src".to_string()],
            actor: "ops".to_string(),
        }),
    }
}

#[test]
fn only_an_agent_verbs_usage_answer_in_a_checkout_loses_the_verb_list() {
    let usage = |verb: &str| {
        usage_report(&UsageError { verb: Some(verb.to_string()), reason: "why".to_string(), json: false })
    };
    let rows = [
        ("an agent verb in a checkout", usage("status"), true, 1, 1),
        ("snapshot in a checkout", usage("snapshot"), true, 1, 1),
        ("an agent verb outside a checkout", usage("status"), false, 2, 1),
        ("a harness verb", usage("land"), true, 2, 0),
        ("an answer that is no usage error", failure_report("status", "why"), true, 1, 0),
    ];
    for (name, report, in_checkout, lines, reads) in rows {
        let read = Cell::new(0);
        let read_folder = |path: &Path| {
            read.set(read.get() + 1);
            if in_checkout {
                Ok(checkout(path))
            } else {
                Err(ContextError::NotAFolder { toplevel: path.to_path_buf() })
            }
        };
        let argv = std::slice::from_ref(&report.verb);
        let answer = with_own_usage(report.clone(), argv, Path::new("/w/a"), &read_folder);
        assert_eq!(answer.lines.len(), lines, "{name}: {answer:?}");
        assert_eq!(answer.lines[0], "why", "{name}");
        assert_eq!(read.get(), reads, "{name}");
        if !in_checkout {
            assert_eq!(answer, report, "{name}");
        }
    }
}

#[test]
fn folder_new_and_upkeep_show_only_their_own_forms_without_reading_a_checkout() {
    let report = usage_report(&UsageError { verb: Some("folder".to_string()), reason: "why".to_string(), json: false });
    let rows = [
        ("folder new", Some("new <path> --parent <branch> --branch <branch> --paths <path>...")),
        ("--json folder --json remove", Some("remove <path> [--drop | --force]")),
        ("folder --actor new widen", Some("widen <folder path> <path>...")),
        ("folder -- narrow", Some("narrow <folder path>")),
        ("folder keep new", None),
    ];
    for (command, form) in rows {
        let argv = command.split_whitespace().map(String::from).collect::<Vec<_>>();
        let answer = with_own_usage(report.clone(), &argv, Path::new("/r"), &|_| panic!("{command}"));
        let Some(form) = form else {
            assert_eq!(answer, report, "{command}");
            continue;
        };
        assert_eq!(answer.lines, ["why"], "{command}");
        assert_eq!(
            answer.next,
            format!("ccwuji folder {form} --actor <name> [--key <operation key>] [--json]"),
            "{command}"
        );
    }
}
