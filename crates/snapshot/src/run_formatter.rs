use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRepo, Runner};
use crate::decide_formatter_result::decide_formatter_result;
use crate::folder_tree::folder_tree;
use crate::formatter_argv::formatter_argv;
use crate::formatter_paths::formatter_paths;
use crate::run_in_group::run_in_group;
use wuji_types::{Formatter, FormatterRun, SnapshotError};
use std::collections::HashSet;
use std::path::PathBuf;
use wuji_types::FsEntryKind;

pub(crate) fn run_formatter<G, R>(
    git: &G,
    fs: &dyn FileSystem,
    runner: &R,
    formatter: Option<&Formatter>,
    extra_folders: &[String],
    size_cap: u64,
) -> Result<Option<FormatterRun>, SnapshotError>
where
    G: GitRepo + GitObjects + GitHistory + GitFolder + ?Sized,
    R: Runner + ?Sized,
{
    let Some(formatter) = formatter else {
        return Ok(None);
    };
    let folder = git.repo();
    let status = git.status_paths(folder).map_err(SnapshotError::Git)?;
    let (head, tree, _) = folder_tree(git, fs, extra_folders, size_cap)?;
    let saved: HashSet<PathBuf> = git.changed_files(&head, &tree).map_err(SnapshotError::Git)?.into_iter().collect();
    let files: HashSet<PathBuf> = status
        .changed
        .iter()
        .chain(&status.untracked)
        .filter(|p| fs.entry(&folder.join(p)).is_ok_and(|m| m.is_some_and(|e| e.kind == FsEntryKind::File)))
        .cloned()
        .collect();
    let paths = formatter_paths(&status, &saved, &files);
    let Some(argv) = formatter_argv(Some(formatter), &paths) else {
        return Ok(None);
    };
    Ok(Some(FormatterRun {
        program: formatter.program.clone(),
        args: formatter.args.clone(),
        paths,
        result: decide_formatter_result(run_in_group(runner, &formatter.program, &argv, folder, formatter.timeout)),
    }))
}
