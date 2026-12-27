//! main_entry: the body of the `ccwuji` binary: reads the arguments and the
//! current directory, runs the verb, prints its report unless it prints nothing, and returns the exit code.
//! `folders_wait_var` is WUJI_FOLDERS_WAIT_SECS as main.rs read it; folders_wait_from turns it into the bound every
//! verb waits for a held `folders` lock, given to run.
//! `--version` (alone or with `--json`) prints its one line, `ccwuji <version> <commit>` or the JSON object, with no
//! `next:` line, and returns 0 without running a verb.
//! Help is answered next (help::help_asked): after --version and before the current directory, config,
//! folder context, lock, recover or snapshot are read, from the help's data alone, so it changes nothing and works
//! in any directory.
//! After the verb runs, every answer carrying savings is logged to the user's savings.jsonl (savings_record), and a
//! plain one prints its "[ccwuji] tokens saved" line only when savings_record's switch says on.
//! Once that answer is written (or, for guard-hook's silent allows, once it is known to print nothing), the
//! MOOT-aware mode gets it (moot's hand_to_moot), with the current directory when it could be read; the exit code and
//! the bytes written are the same either way. Version and help answers carry no events and are not handed on.
//! No sibling unit test: it reads the process's arguments and directory and prints; cli's unit tests
//! cover the reports. Integration tests to write (not written here), with the binary as a child process in a throwaway
//! repository: `ccwuji init --actor h --origin main --integration integration --remote origin --require-none`
//! writes the config, exit 0, stdout ending "next: ccwuji folder zone <zone> <path>"; the same again is exit 0
//! "already-done" with the file byte-identical; other values are exit 3 naming the keys; --replace rewrites,
//! exit 0; init without --actor is exit 2; an unknown verb is exit 2 listing the verbs; --json prints one JSON
//! object on one line and nothing else; run outside a git repository init is exit 2, outcome "not-a-repository"; a non-UTF-8
//! argument is exit 2; a held lock is exit 4 naming the holder and since, and recover runs before the act (with
//! ccwuji join, the first ref-moving verb); an agent verb in a git worktree with no Wuji record is refused, exit 3,
//! outcome "not-a-folder", and outside any git repository exit 2, outcome "not-a-repository" (with ccwuji join, the
//! first agent verb); `ccwuji guard-hook` allowing a move with no chained hook to run prints nothing on stdout or
//! stderr, exit 0, also with --json, and one that ran the repository's own hook exits with that hook's code
//! (CHAINED_EXIT); `ccwuji --version` prints one line "ccwuji <crate version>
//! <12 hex or unknown>" and nothing else, exit 0, and with --json (either order) one object {verb: "version", ok,
//! version, commit} on one line, exit 0; `ccwuji help`, `ccwuji --help` and `ccwuji resolve --help` outside any
//! repository are exit 0; `ccwuji help` in a directory that has been removed is exit 0; `ccwuji save --help` in a
//! request folder with unsaved work is exit 0, saves nothing and writes no op; `ccwuji help nosuch` is exit 2.

use std::ffi::OsString;
use std::io::Write;

use super::folders_wait_from;
use crate::add_release::sample_asked;
use crate::guard_hook::CHAINED_EXIT;
use crate::help::{help_asked, help_report, scan_help_words};
use crate::moot::hand_to_moot;
use verbs::report::Report;
use crate::savings_record::record_savings;
use crate::version::{version_asked, version_text};
use crate::{prints_nothing, render_json, render_plain, run};
use verbs::args::{usage_report, UsageError, ADD_RELEASE_SPEC};
use verbs::report::failure_report;

pub fn main_entry(folders_wait_var: Option<OsString>) -> i32 {
    // Keeps WUJI_MARKER's bytes in the binary, debug and release, so `ccwuji guard install` can find them.
    std::hint::black_box(&crate::path::WUJI_MARKER);
    let words = std::env::args_os().skip(1).collect::<Vec<OsString>>();
    let json = words.iter().take_while(|word| *word != "--").any(|word| word == "--json");
    let argv = words.iter().map(|word| word.clone().into_string()).collect::<Result<Vec<String>, OsString>>();
    if let Ok(Some(json)) = argv.as_deref().map(version_asked) {
        let text = version_text(env!("CARGO_PKG_VERSION"), env!("WUJI_COMMIT"), json);
        let mut stdout = std::io::stdout().lock();
        let _ = stdout.write_all(text.as_bytes()).and_then(|()| stdout.flush());
        return 0;
    }
    let lossy = words.iter().map(|word| word.to_string_lossy().into_owned()).collect::<Vec<String>>();
    let help = match &argv {
        Ok(argv) => help_asked(argv),
        Err(_) if scan_help_words(&lossy).flagged => help_asked(&lossy),
        Err(_) => None,
    };
    if let Some(request) = help {
        let report = help_report(&request);
        write_report(&report, request.json);
        return report.exit as i32;
    }
    if let Ok(argv) = &argv {
        if let Some(asked) = sample_asked(argv) {
            return write_sample(asked);
        }
    }
    let cwd = std::env::current_dir();
    let (report, json) = match (argv, &cwd) {
        (Err(word), _) => {
            let reason = format!("the argument {:?} is not UTF-8", word.to_string_lossy());
            (usage_report(&UsageError { verb: None, reason, json }), json)
        }
        (Ok(_), Err(error)) => (failure_report("", &format!("cannot read the current directory: {error}")), json),
        (Ok(argv), Ok(cwd)) => {
            let (report, json) = run(&argv, cwd, folders_wait_from(folders_wait_var.as_deref()));
            (record_savings(report, json, cwd), json)
        }
    };
    let cwd = cwd.ok();
    if !prints_nothing(&report) {
        write_report(&report, json);
        hand_to_moot(&report, cwd.as_deref());
        return report.exit as i32;
    }
    hand_to_moot(&report, cwd.as_deref());
    CHAINED_EXIT.get().copied().unwrap_or(report.exit as i32)
}

fn write_sample(asked: Result<String, UsageError>) -> i32 {
    let report = match asked.map(|name| land::release_sample(&name).ok_or(name)) {
        Ok(Ok(text)) => {
            write_text(text);
            return 0;
        }
        Ok(Err(name)) => failure_report(ADD_RELEASE_SPEC.name, &format!("land holds no sample named {name}")),
        Err(usage) => usage_report(&usage),
    };
    write_report(&report, false);
    report.exit as i32
}

fn write_report(report: &Report, json: bool) {
    write_text(&if json { render_json(report) } else { render_plain(report) });
}

fn write_text(text: &str) {
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(text.as_bytes()).and_then(|()| stdout.flush());
}
