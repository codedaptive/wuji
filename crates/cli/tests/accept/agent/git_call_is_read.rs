//! Whether a git call only reads (step 4's check 3; config and remote read only in the forms named below).

/// The subcommands that are reads whatever follows them (`version` is the git floor check every verb but the exempt
/// ones makes first); `config` and `remote` are reads only in the forms `git_call_is_read` names.
const READS: [&str; 10] =
    ["status", "diff", "log", "show", "ls-files", "rev-parse", "blame", "grep", "cat-file", "version"];

pub fn git_call_is_read(args: &[String]) -> bool {
    let mut rest = args.iter();
    rest.next();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "-C" | "-c" => {
                rest.next();
            }
            option if option.starts_with('-') => {}
            "config" => return config_is_read(rest.as_slice()),
            "remote" => return remote_is_read(rest.as_slice()),
            subcommand => return READS.contains(&subcommand),
        }
    }
    true
}

fn config_is_read(rest: &[String]) -> bool {
    let mut reading = false;
    let mut positionals = 0;
    let mut args = rest.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--file" | "-f" | "--blob" => {
                args.next();
            }
            "--get" | "--get-all" | "--get-regexp" | "--list" | "-l" => reading = true,
            "--global" | "--system" | "--local" | "--worktree" | "--includes" | "-z" | "--null" => {}
            option if option.starts_with("--file=") || option.starts_with("--blob=") => {}
            option if option.starts_with('-') => return false,
            _ => positionals += 1,
        }
    }
    reading || positionals == 1
}

/// `rest` is everything after `remote`.
fn remote_is_read(rest: &[String]) -> bool {
    match rest {
        [] => true,
        [flag] => flag == "-v" || flag == "--verbose",
        [sub, after @ ..] => {
            sub == "get-url"
                && after.iter().all(|arg| arg == "--push" || arg == "--all" || !arg.starts_with('-'))
                && after.iter().filter(|arg| !arg.starts_with('-')).count() == 1
        }
    }
}
