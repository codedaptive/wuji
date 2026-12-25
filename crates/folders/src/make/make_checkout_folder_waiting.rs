use wuji_api::{GitFolder, GitRefs, GitRepo, LogOps};
use wuji_types::{sparse_paths, CheckoutRecord, FolderError, LockWait, Oid, PlanError};

use super::check_free_to_make::check_free_to_make;
use super::fill_checkout::fill_checkout;
use super::make_on_new_branch::make_on_new_branch;
use super::record_new_checkout::record_new_checkout;
use super::{existing_folder, with_folders_lock, FolderSetup};

pub fn make_checkout_folder_waiting<G: GitRepo + GitRefs + GitFolder + ?Sized, L: LogOps>(
    setup: &FolderSetup<'_, G>,
    log: &L,
    parent: &str,
    branch: &str,
    paths: &[String],
    start: &Oid,
    wait: LockWait<'_>,
) -> Result<CheckoutRecord, FolderError> {
    branch_name(parent)?;
    let name = branch_name(branch)?;
    let record = CheckoutRecord {
        branch: branch.to_string(),
        parent: parent.to_string(),
        base: start.clone(),
        paths: sparse_paths(paths, &[]).map_err(FolderError::Plan)?,
        actor: setup.actor.clone(),
    };
    let git_dir = with_folders_lock(log, &format!("folders:make:{branch}"), wait, || {
        check_new_checkout(setup, &record, name)?;
        make_on_new_branch(setup, log, name, start)?;
        record_new_checkout(setup.git, setup.fs, &setup.path, record)
    })?;
    fill_checkout(setup.git, log, setup.fs, &setup.path, &git_dir, &format!("folder:make:{branch}"), wait)
}

fn branch_name(refname: &str) -> Result<&str, FolderError> {
    refname.strip_prefix("refs/heads/").ok_or_else(|| {
        FolderError::Plan(PlanError { reason: format!("{refname:?} is not a full branch name, refs/heads/<name>") })
    })
}

fn check_new_checkout<G: GitRepo + GitRefs + GitFolder + ?Sized>(
    setup: &FolderSetup<'_, G>,
    record: &CheckoutRecord,
    name: &str,
) -> Result<(), FolderError> {
    if setup.git.read_ref(&record.branch).map_err(FolderError::Git)?.is_some() {
        return Err(FolderError::BranchExists { branch: record.branch.clone() });
    }
    if setup.git.read_ref(&record.parent).map_err(FolderError::Git)?.is_none() {
        return Err(FolderError::ParentMissing { parent: record.parent.clone() });
    }
    if let Some(existing) = existing_folder(setup.git, setup.fs, &setup.path)? {
        return Err(FolderError::DifferentFolder { path: setup.path.clone(), existing });
    }
    check_free_to_make(setup, name)
}
