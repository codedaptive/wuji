const DEVELOP_CANDIDATE: &str = r#"version = 1

[version_source]
kind = "tags"
tag = "v{major}.{minor}.{patch}"

[line]
base = "develop"

[[line.branch]]
role = "develop"
name = "develop-{major}.{minor}.x"

[[line.branch]]
role = "candidate"
name = "candidate-{major}.{minor}.x"

[publish]
remotes = ["origin"]
"#;

const DEVELOP_ONLY: &str = r#"version = 1

[version_source]
kind = "tags"
tag = "v{major}.{minor}.{patch}"

[line]
base = "develop"

[[line.branch]]
role = "develop"
name = "develop-{major}.{minor}.x"

[publish]
remotes = ["origin"]
"#;

pub fn release_sample(name: &str) -> Option<&'static str> {
    match name {
        "develop-candidate" => Some(DEVELOP_CANDIDATE),
        "develop-only" => Some(DEVELOP_ONLY),
        _ => None,
    }
}
