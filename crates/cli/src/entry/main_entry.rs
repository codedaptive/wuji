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
