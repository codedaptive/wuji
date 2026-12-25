// codechi:test rit
use crate::support::{argv, assert_snapshot_written, blob, formatter, op_records, read_ref, tree_names, write, Fixture};
use snapshot::{folder_saved_state, run_in_group, snapshot_folder_formatted};
use std::{ffi::OsString, io, path::{Path, PathBuf}, time::Duration};
use system_memory::{Answer, Memory, Method, RunCall};
use wuji_api::{GitFolder, Runner};
use wuji_types::{
    ChildEnd, ChildExit, Formatter, FormatterResult, GitError, GroupRunEnd, OplogError, RefusedFile, SnapshotError,
    DEFAULT_SIZE_CAP,
};

struct AfterFormat<'a, F: Fn()> {
    memory: &'a Memory,
    act: F,
}

impl<F: Fn()> Runner for AfterFormat<'_, F> {
    fn run(&self, program: &Path, argv: &[OsString], folder: &Path, limit: Duration) -> io::Result<ChildExit> {
        let exit = self.memory.run(program, argv, folder, limit);
        (self.act)();
        exit
    }

    fn start_detached(&self, program: &Path, argv: &[OsString], folder: &Path) -> io::Result<()> {
        let started = self.memory.start_detached(program, argv, folder);
        (self.act)();
        started
    }

    fn run_attached(
        &self, program: &Path, argv: &[OsString], folder: &Path, input: Option<&[u8]>,
    ) -> io::Result<ChildEnd> {
        let end = self.memory.run_attached(program, argv, folder, input);
        (self.act)();
        end
    }
}

fn call(f: &Fixture, parts: &[&str]) -> RunCall {
    RunCall {
        program: PathBuf::from("/wuji-fixture/bin/format"),
        argv: argv(parts),
        folder: f.top.clone(),
        limit: Duration::from_secs(60),
    }
}

#[test]
fn a_rewriting_formatter_runs_once_with_literal_argv_in_the_folder_and_the_snapshot_follows() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"unformatted tracked\n");
    write(&f, "-dash.txt", b"unformatted dash\n");
    write(&f, "space file.txt", b"unformatted space\n");
    let index_before = f.git.index_tree(&f.top).unwrap();
    let run = formatter(&f, Answer::Exited { code: Some(0), stderr: vec![] });
    let files = &*f.files;
    let saved = snapshot_folder_formatted(f.git, &f.log, files, files, &f.target, &[], DEFAULT_SIZE_CAP, Some(&run)).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    let formatted = saved.formatted.as_ref().unwrap();
    assert_eq!(formatted.program, run.program);
    assert_eq!(formatted.args, run.args);
    assert_eq!(
        formatted.paths,
        vec![PathBuf::from("root.txt"), PathBuf::from("-dash.txt"), PathBuf::from("space file.txt")]
    );
    assert_eq!(formatted.result, FormatterResult::Formatted);
    let expected = call(&f, &["literal $(touch unexpected)", "--", "root.txt", "-dash.txt", "space file.txt"]);
    assert_eq!(files.calls(), vec![expected]);
    assert_eq!(tree_names(&f, &saved.tree), ["-dash.txt", "root.txt", "space file.txt"]);
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index_before);
    let records = op_records(&f);
    assert!(folder_saved_state(f.git, files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    write(&f, "root.txt", b"dirty again\n");
    assert!(!folder_saved_state(f.git, files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    assert_eq!(files.calls().len(), 1);
    assert_eq!(op_records(&f), records);
}

#[test]
fn how_the_formatter_ended_is_reported_and_the_snapshot_still_records_the_files() {
    for (row, answer, expected) in [
        (
            "exit zero drops its stderr",
            Answer::Exited { code: Some(0), stderr: b"warning\n".to_vec() },
            FormatterResult::Formatted,
        ),
        (
            "exit one carries code and stderr",
            Answer::Exited { code: Some(1), stderr: b"formatter said no\n".to_vec() },
            FormatterResult::Failed { code: Some(1), stderr: "formatter said no\n".into() },
        ),
        (
            "killed by a signal has no code",
            Answer::Exited { code: None, stderr: b"killed\n".to_vec() },
            FormatterResult::Failed { code: None, stderr: "killed\n".into() },
        ),
        (
            "timed out carries the formatter's limit and stderr",
            Answer::TimedOut { stderr: b"slow\n".to_vec() },
            FormatterResult::TimedOut { limit: Duration::from_secs(60), stderr: "slow\n".into() },
        ),
    ] {
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"save despite the formatter\n");
        let run = formatter(&f, answer);
        let files = &*f.files;
        let saved = snapshot_folder_formatted(f.git, &f.log, files, files, &f.target, &[], DEFAULT_SIZE_CAP, Some(&run)).unwrap();
        assert_snapshot_written(&f, &saved, &f.head);
        let formatted = saved.formatted.as_ref().unwrap();
        assert_eq!(formatted.paths, vec![PathBuf::from("root.txt")], "{row}");
        assert_eq!(formatted.result, expected, "{row}");
        assert_eq!(blob(&f, &saved.tree, "root.txt"), b"save despite the formatter\n", "{row}");
        assert_eq!(files.calls(), vec![call(&f, &["literal $(touch unexpected)", "--", "root.txt"])], "{row}");
    }
}

#[test]
fn a_formatter_the_runner_cannot_start_is_spawn_failed_and_does_not_prevent_the_snapshot_or_log() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"save despite a missing program\n");
    let run = Formatter {
        program: PathBuf::from("/wuji-fixture/bin/not-installed"),
        args: argv(&["--"]),
        timeout: Duration::from_secs(60),
    };
    let files = &*f.files;
    let saved = snapshot_folder_formatted(f.git, &f.log, files, files, &f.target, &[], DEFAULT_SIZE_CAP, Some(&run)).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    let formatted = saved.formatted.as_ref().unwrap();
    assert_eq!(formatted.program, run.program);
    assert_eq!(formatted.args, run.args);
    assert_eq!(formatted.paths, vec![PathBuf::from("root.txt")]);
    assert_eq!(formatted.result, FormatterResult::SpawnFailed { error: "entity not found".into() });
    assert_eq!(blob(&f, &saved.tree, "root.txt"), b"save despite a missing program\n");
    assert_eq!(files.calls().len(), 1);
}

#[test]
fn run_in_group_passes_its_arguments_to_the_runner_and_reports_how_the_command_ended() {
    let program = Path::new("/wuji-fixture/bin/tool");
    let folder = Path::new("/wuji-fixture/snapshot-folder");
    let limit = Duration::from_secs(9);
    for (row, answer, expected) in [
        (
            "exit zero keeps its stderr",
            Some(Answer::Exited { code: Some(0), stderr: b"warn\n".to_vec() }),
            GroupRunEnd::Exited { code: Some(0), stderr: "warn\n".into() },
        ),
        (
            "a signal leaves no code",
            Some(Answer::Exited { code: None, stderr: b"x".to_vec() }),
            GroupRunEnd::Exited { code: None, stderr: "x".into() },
        ),
        (
            "stderr is cut at 4096 bytes",
            Some(Answer::Exited { code: Some(1), stderr: vec![b'e'; 5000] }),
            GroupRunEnd::Exited { code: Some(1), stderr: "e".repeat(4096) },
        ),
        (
            "a timeout carries the call's limit and stderr",
            Some(Answer::TimedOut { stderr: b"partial\n".to_vec() }),
            GroupRunEnd::TimedOut { limit, stderr: "partial\n".into() },
        ),
        ("a missing program", None, GroupRunEnd::SpawnFailed { error: "entity not found".into() }),
    ] {
        let memory = Memory::new();
        if let Some(answer) = answer {
            memory.set_answer(program, answer);
        }
        let args = argv(&["--flag", "a b"]);
        assert_eq!(run_in_group(&memory, program, &args, folder, limit), expected, "{row}");
        let sent = RunCall { program: program.to_owned(), argv: args, folder: folder.to_owned(), limit };
        assert_eq!(memory.calls(), vec![sent], "{row}");
    }
}

#[test]
fn clean_folder_has_no_formatter_invocation_but_the_first_snapshot_is_written() {
    let f = Fixture::new(&[]);
    let run = formatter(&f, Answer::Exited { code: Some(77), stderr: vec![] });
    let files = &*f.files;
    let saved = snapshot_folder_formatted(f.git, &f.log, files, files, &f.target, &[], DEFAULT_SIZE_CAP, Some(&run)).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    assert_eq!(saved.formatted, None);
    assert!(files.calls().is_empty());
    assert_eq!(blob(&f, &saved.tree, "root.txt"), b"base\n");
}

#[test]
fn no_formatter_never_reads_git_status_and_returns_none_while_saving_changed_files() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"no formatter configured\n");
    f.git.fail_once("status_paths", GitError::refusal(vec![], "status must not be read"));
    let files = &*f.files;
    let saved = snapshot_folder_formatted(f.git, &f.log, files, files, &f.target, &[], DEFAULT_SIZE_CAP, None).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    assert_eq!(saved.formatted, None);
    assert!(files.calls().is_empty());
    assert_eq!(blob(&f, &saved.tree, "root.txt"), b"no formatter configured\n");
    assert!(f.git.status_paths(&f.top).is_err(), "the queued failure was consumed by an earlier status read");
}

#[test]
fn a_failed_status_read_is_the_git_error_and_the_formatter_never_runs() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"unformatted\n");
    let run = formatter(&f, Answer::Exited { code: Some(0), stderr: vec![] });
    let failure = GitError::refusal(vec![], "status failed");
    f.git.fail_once("status_paths", failure.clone());
    let files = &*f.files;
    match snapshot_folder_formatted(f.git, &f.log, files, files, &f.target, &[], DEFAULT_SIZE_CAP, Some(&run)) {
        Err(SnapshotError::Git(error)) => assert_eq!(error, failure),
        other => panic!("expected Git, got {other:?}"),
    }
    assert!(files.calls().is_empty());
    assert_eq!(read_ref(&f, &f.refname), None);
    assert!(op_records(&f).is_empty());
}

#[test]
fn a_failed_tree_build_before_or_after_the_formatter_is_the_git_error_and_writes_no_snapshot() {
    for (row, before) in [("before the formatter", true), ("after the formatter", false)] {
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"unformatted\n");
        let run = formatter(&f, Answer::Exited { code: Some(0), stderr: vec![] });
        let failure = GitError::refusal(vec![], "tree failed");
        if before {
            f.git.fail_once("snapshot_tree_excluding", failure.clone());
        }
        let runner = AfterFormat {
            memory: &*f.files,
            act: || {
                if !before {
                    f.git.fail_once("snapshot_tree_excluding", failure.clone());
                }
            },
        };
        let result = snapshot_folder_formatted(f.git, &f.log, &*f.files, &runner, &f.target, &[], DEFAULT_SIZE_CAP, Some(&run));
        match result {
            Err(SnapshotError::Git(error)) => assert_eq!(error, failure, "{row}"),
            other => panic!("{row}: expected Git, got {other:?}"),
        }
        assert_eq!(f.files.calls().len(), usize::from(!before), "{row}");
        assert_eq!(read_ref(&f, &f.refname), None, "{row}");
        assert!(op_records(&f).is_empty(), "{row}");
    }
}

#[test]
fn a_ref_commit_or_op_failure_after_the_formatter_is_propagated_and_the_formatter_still_ran() {
    for method in ["read_ref", "commit_tree", "apply"] {
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"unformatted\n");
        let run = formatter(&f, Answer::Exited { code: Some(0), stderr: vec![] });
        let failure = GitError::refusal(vec![], "failed");
        match method {
            "apply" => f.log.fail_once("apply", OplogError::UnknownOp { op_id: "missing".into() }),
            _ => f.git.fail_once(method, failure.clone()),
        }
        let files = &*f.files;
        let result = snapshot_folder_formatted(f.git, &f.log, files, files, &f.target, &[], DEFAULT_SIZE_CAP, Some(&run));
        match result {
            Err(SnapshotError::Git(error)) if method != "apply" => assert_eq!(error, failure, "{method}"),
            Err(SnapshotError::Oplog(OplogError::UnknownOp { op_id })) if method == "apply" => {
                assert_eq!(op_id, "missing");
            }
            other => panic!("{method}: unexpected {other:?}"),
        }
        assert_eq!(files.calls().len(), 1, "{method}");
        assert_eq!(read_ref(&f, &f.refname), None, "{method}");
    }
}

#[test]
fn the_cap_is_applied_again_to_a_file_the_formatter_resized() {
    let f = Fixture::new(&[]);
    write(&f, "new.txt", b"abc");
    let run = formatter(&f, Answer::Exited { code: Some(0), stderr: vec![] });
    let runner = AfterFormat { memory: &*f.files, act: || write(&f, "new.txt", b"123456789") };
    let saved = snapshot_folder_formatted(f.git, &f.log, &*f.files, &runner, &f.target, &[], 8, Some(&run)).unwrap();
    assert_eq!(saved.formatted.as_ref().unwrap().paths, vec![PathBuf::from("new.txt")]);
    assert_eq!(saved.refused, vec![RefusedFile { path: PathBuf::from("new.txt"), size: 9, cap: 8 }]);
    assert_eq!(tree_names(&f, &saved.tree), ["root.txt"]);
}

#[test]
fn an_argument_list_too_long_is_one_spawn_failure_and_the_snapshot_still_goes_ahead() {
    let f = Fixture::new(&[]);
    for name in ["a.txt", "b.txt", "c.txt"] {
        write(&f, name, b"x\n");
    }
    let run = formatter(&f, Answer::Exited { code: Some(0), stderr: vec![] });
    f.files.fail_once(Method::Run, io::ErrorKind::ArgumentListTooLong.into());
    let files = &*f.files;
    let saved = snapshot_folder_formatted(f.git, &f.log, files, files, &f.target, &[], DEFAULT_SIZE_CAP, Some(&run)).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    let formatted = saved.formatted.as_ref().unwrap();
    assert_eq!(formatted.result, FormatterResult::SpawnFailed { error: "argument list too long".into() });
    assert_eq!(formatted.paths, vec![PathBuf::from("a.txt"), PathBuf::from("b.txt"), PathBuf::from("c.txt")]);
    assert_eq!(files.calls(), vec![call(&f, &["literal $(touch unexpected)", "--", "a.txt", "b.txt", "c.txt"])]);
    assert_eq!(tree_names(&f, &saved.tree), ["a.txt", "b.txt", "c.txt", "root.txt"]);
}

#[test]
fn a_reused_previous_snapshot_still_returns_the_formatter_run_and_the_refusals() {
    let f = Fixture::new(&[]);
    write(&f, "a.txt", b"x\n");
    write(&f, "big.bin", b"123456789");
    let run = formatter(&f, Answer::Exited { code: Some(0), stderr: vec![] });
    let files = &*f.files;
    let first = snapshot_folder_formatted(f.git, &f.log, files, files, &f.target, &[], 8, Some(&run)).unwrap();
    assert!(first.written);
    let again = snapshot_folder_formatted(f.git, &f.log, files, files, &f.target, &[], 8, Some(&run)).unwrap();
    assert!(!again.written);
    assert_eq!(again.commit, first.commit);
    assert_eq!(again.refused, vec![RefusedFile { path: PathBuf::from("big.bin"), size: 9, cap: 8 }]);
    let formatted = again.formatted.unwrap();
    assert_eq!(formatted.paths, vec![PathBuf::from("a.txt")]);
    assert_eq!(formatted.result, FormatterResult::Formatted);
    assert_eq!(files.calls().len(), 2);
    assert_eq!(op_records(&f).len(), 2);
}
