use crate::OplogError;

pub fn ref_format_verdict(refname: &str, well_formed: bool) -> Result<(), OplogError> {
    if well_formed {
        return Ok(());
    }
    Err(OplogError::BadMove {
        refname: refname.to_string(),
        reason: "is not a valid ref name (git check-ref-format refused it)".to_string(),
    })
}
