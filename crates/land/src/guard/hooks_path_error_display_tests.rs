// codechi:test rit
//! HooksPathError texts for Relative and Shared. The Git arm prints gitio's own text, so its case runs another
//! crate's Display: it is in tests/land_rit/check_hooks_path.rs, not here.

use std::path::PathBuf;

use gitio::ConfigScope;

use super::HooksPathError;

/// Each refusal and the exact text it must read as.
#[test]
fn refusal_texts() {
    let rows = [
        (
            HooksPathError::Relative { value: PathBuf::from(".husky") },
            "core.hooksPath is \".husky\", not an absolute path: git resolves a relative hooks path in each folder, so \
             one install cannot guard them all",
        ),
        (
            HooksPathError::Relative { value: PathBuf::from("") },
            "core.hooksPath is \"\", not an absolute path: git resolves a relative hooks path in each folder, so one \
             install cannot guard them all",
        ),
        (
            HooksPathError::Shared {
                value: PathBuf::from("/srv/hooks"),
                scope: ConfigScope::Global,
                origin: PathBuf::from("/home/u/.gitconfig"),
                folder: PathBuf::from("/srv/hooks"),
            },
            "core.hooksPath is \"/srv/hooks\", set in the global git config (/home/u/.gitconfig): every repository \
             that uses that config shares the hooks folder /srv/hooks",
        ),
        (
            HooksPathError::Shared {
                value: PathBuf::from("~/hooks"),
                scope: ConfigScope::System,
                origin: PathBuf::from("/etc/gitconfig"),
                folder: PathBuf::from("/home/u/hooks"),
            },
            "core.hooksPath is \"~/hooks\", set in the system git config (/etc/gitconfig): every repository that \
             uses that config shares the hooks folder /home/u/hooks",
        ),
    ];
    let wrong: Vec<String> = rows
        .iter()
        .filter(|(err, expected)| err.to_string() != *expected)
        .map(|(err, expected)| format!("{err:?}:\n  expected {expected}\n  got      {err}"))
        .collect();
    assert!(wrong.is_empty(), "rows answered wrong:\n{}", wrong.join("\n"));
}
