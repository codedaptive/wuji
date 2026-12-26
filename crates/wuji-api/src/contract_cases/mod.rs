mod contract_cases_op_log_file;
mod contract_cases_lock_files;
mod contract_cases_pid_probe;
mod contract_cases_this_process;
mod contract_cases_clock;
mod contract_cases_entropy;
mod contract_cases_join_ops;
mod contract_cases_snapshot_ops;
mod contract_cases_folders_ops;
mod contract_cases_folder_records;
mod contract_cases_land_ops;
mod contract_cases_log_ops;
mod contract_cases_file_system;
mod contract_cases_runner;
mod contract_cases_repo;
mod contract_cases_repo_bare;
mod contract_cases_refs;
mod contract_cases_objects;
mod contract_cases_history;
mod contract_cases_remote;
mod contract_cases_remote_named;
mod contract_cases_folder;

#[macro_export]
macro_rules! contract_cases {
    (@tests $suite:ident, $factory:ident, $($(#[$meta:meta])* $case:ident $(($($hook:ident),+))?),+ $(,)?) => {
        mod $suite {
            $(
                $(#[$meta])*
                #[test]
                fn $case() {
                    $crate::contract::$suite::$case(super::$factory $($(, super::$hook)+)?);
                }
            )+
        }
    };
    (op_log_file, $factory:ident, $write_log:ident) => {
        $crate::contract_cases_op_log_file!($factory, $write_log);
    };
    (lock_files, $factory:ident) => {
        $crate::contract_cases_lock_files!($factory);
    };
    (pid_probe, $factory:ident) => {
        $crate::contract_cases_pid_probe!($factory);
    };
    (this_process, $factory:ident) => {
        $crate::contract_cases_this_process!($factory);
    };
    (clock, $factory:ident) => {
        $crate::contract_cases_clock!($factory);
    };
    (entropy, $factory:ident) => {
        $crate::contract_cases_entropy!($factory);
    };
    (join_ops, $factory:ident, $git:ident) => {
        $crate::contract_cases_join_ops!($factory, $git);
    };
    (snapshot_ops, $factory:ident, $git:ident) => {
        $crate::contract_cases_snapshot_ops!($factory, $git);
    };
    (folders_ops, $factory:ident) => {
        $crate::contract_cases_folders_ops!($factory);
    };
    (folder_records, $factory:ident) => {
        $crate::contract_cases_folder_records!($factory);
    };
    (land_ops, $factory:ident) => {
        $crate::contract_cases_land_ops!($factory);
    };
    (log_ops, $factory:ident, $git:ident, $hold:ident) => {
        $crate::contract_cases_log_ops!($factory, $git, $hold);
    };
    (file_system, $factory:ident) => {
        $crate::contract_cases_file_system!($factory);
    };
    (runner, $factory:ident) => {
        $crate::contract_cases_runner!($factory);
    };
    (repo, $factory:ident) => {
        $crate::contract_cases_repo!($factory);
    };
    (repo_bare, $factory:ident) => {
        $crate::contract_cases_repo_bare!($factory);
    };
    (refs, $factory:ident) => {
        $crate::contract_cases_refs!($factory);
    };
    (objects, $factory:ident, $typed:ident) => {
        $crate::contract_cases_objects!($factory, $typed);
    };
    (history, $factory:ident, $typed:ident) => {
        $crate::contract_cases_history!($factory, $typed);
    };
    (remote, $factory:ident) => {
        $crate::contract_cases_remote!($factory);
    };
    (remote_named, $factory:ident) => {
        $crate::contract_cases_remote_named!($factory);
    };
    (folder, $factory:ident, $gone:ident, $link:ident, $unmerge:ident, $ignore:ident, $typed:ident, $place:ident, $runnable:ident, $link_target:ident, $pin:ident, $refuse:ident) => {
        $crate::contract_cases_folder!($factory, $gone, $link, $unmerge, $ignore, $typed, $place, $runnable, $link_target, $pin, $refuse);
    };
}
