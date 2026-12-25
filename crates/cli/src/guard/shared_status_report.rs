//! The report of an `ccwuji guard status` that found core.hooksPath set in the system or global config: a hooks
//! folder shared with other repositories, in the words `ccwuji guard install` refuses it with.
//! shared_status_report_tests checks it without Wuji's hooks and with each of them in the shared folder.

use std::path::Path;

use wuji_types::{GuardState, HookState, HooksPathError, SharedHooksPath};

use super::{guard_fields, hooks_path_report};
use verbs::report::{next_word, ExitCode, Report};

/// Exit 0 Done (status changes nothing), outcome "shared-hooks-folder". Lines: install's Shared lines 1, 2 and 4
/// (hooks_path_report over `shared` and `common`), then "the guard's hooks are in that shared folder now" when
/// either hook in `state` is Wuji's, else that install will refuse it until this repository has a hooks folder of
/// its own. Owner: install's. Next: install's; with Wuji's hooks in the shared folder it goes on to delete them from
/// that folder once no other guarded repository uses it, the folder through report::next_word. Fields:
/// guard_fields(state).
pub fn shared_status_report(state: &GuardState, shared: &SharedHooksPath, common: &Path) -> Report {
    let SharedHooksPath { value, scope, origin, folder } = shared.clone();
    let shown = folder.display().to_string();
    let install = hooks_path_report(&HooksPathError::Shared { value, scope, origin, folder }, common);
    let wuji = state.reference_transaction == HookState::Wuji || state.pre_push == HookState::Wuji;
    let mut lines: Vec<String> = [0, 1, 3].iter().filter_map(|index| install.lines.get(*index).cloned()).collect();
    let next = if wuji {
        lines.push("the guard's hooks are in that shared folder now".to_string());
        format!(
            "{}, then delete the hooks whose last line is exec ccwuji guard-hook from {} once no other guarded \
             repository uses it",
            install.next,
            next_word(&shown)
        )
    } else {
        lines.push("ccwuji guard install will refuse it until this repository has a hooks folder of its own".to_string());
        install.next
    };
    Report {
        verb: install.verb,
        exit: ExitCode::Done,
        outcome: install.outcome,
        lines,
        owner: install.owner,
        next,
        fields: guard_fields(state),
    }
}
