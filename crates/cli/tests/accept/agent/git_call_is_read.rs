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

fn config_is_read(mut rest: &[String]) -> bool {
    if let Some(read) = config_subcommand_is_read(rest) {
        return read;
    }
    let mut reading = false;
    let mut positionals = 0;
    while let [arg, after @ ..] = skip_allowed_options(rest) {
        match arg.as_str() {
            "--get" | "--get-all" | "--get-regexp" | "--list" | "-l" => reading = true,
            option if option.starts_with('-') => return false,
            _ => positionals += 1,
        }
        rest = after;
    }
    reading || positionals == 1
}

fn config_subcommand_is_read(rest: &[String]) -> Option<bool> {
    let [subcommand, after @ ..] = skip_allowed_options(rest) else {
        return None;
    };
    match subcommand.as_str() {
        "get" => Some(count_names(after, &["--all", "--regexp"]) == Some(1)),
        "list" => Some(count_names(after, &[]) == Some(0)),
        "set" | "unset" | "rename-section" | "remove-section" | "edit" => Some(false),
        _ => None,
    }
}

fn count_names(mut rest: &[String], flags: &[&str]) -> Option<usize> {
    let mut names = 0;
    while let [arg, after @ ..] = skip_allowed_options(rest) {
        if !arg.starts_with('-') {
            names += 1;
        } else if !flags.contains(&arg.as_str()) {
            return None;
        }
        rest = after;
    }
    Some(names)
}

fn skip_allowed_options(mut rest: &[String]) -> &[String] {
    while let [option, after @ ..] = rest {
        rest = match option.as_str() {
            "--file" | "-f" | "--blob" => after.get(1..).unwrap_or_default(),
            "--global" | "--system" | "--local" | "--worktree" | "--includes" | "-z" | "--null" => after,
            option if option.starts_with("--file=") || option.starts_with("--blob=") => after,
            _ => return rest,
        };
    }
    rest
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
