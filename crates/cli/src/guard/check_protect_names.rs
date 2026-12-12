use land::LandRefs;

pub fn check_protect_names(names: &[String], refs: &LandRefs, well_formed: impl Fn(&str) -> bool) -> Result<(), String> {
    for name in names {
        if !well_formed(&format!("refs/heads/{name}")) {
            return Err(format!("--protect {name:?} does not make a well-formed refs/heads/<name> ref name"));
        }
        if name == &refs.origin_branch {
            return Err(format!("{name} is the origin branch, which the guard holds already"));
        }
        if name == &refs.integration_branch {
            return Err(format!("{name} is the integration branch, which the guard holds already"));
        }
    }
    Ok(())
}
