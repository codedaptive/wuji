use super::NotFullRefName;

pub fn check_full_ref_name(refname: &str) -> Result<(), NotFullRefName> {
    if refname.starts_with("refs/") {
        Ok(())
    } else {
        Err(NotFullRefName)
    }
}
