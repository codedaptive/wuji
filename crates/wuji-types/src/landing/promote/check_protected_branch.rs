use crate::PromoteError;

pub fn check_protected_branch(protected: &[String], branch: &str) -> Result<(), PromoteError> {
    if !protected.iter().any(|name| name == branch) {
        return Err(PromoteError::NotProtected { branch: branch.into() });
    }
    Ok(())
}
