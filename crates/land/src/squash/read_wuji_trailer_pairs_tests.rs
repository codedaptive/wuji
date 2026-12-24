// codechi:test zit
use git_memory::GitMemory;
use wuji_types::{ChangeId, ChangeIdError, GitError, WujiTrailerError};

enum Want {
    Read {
        pairs: &'static [(&'static str, &'static str)],
        change_id: &'static str,
        request: &'static str,
        zone: &'static str,
    },
    ChangeId { text: &'static str },
    Git(GitError),
}

#[test]
fn read_wuji_trailer_pairs() {
    let valid = "squash\n\nWuji-Change-Id: kzlymxnwovpuqtrssrtqupvowxnymlzk\nWuji-Request: r1\nWuji-Zone: core\n";
    let failure = GitError::refusal(vec!["interpret-trailers".into()], "trailers failed");
    let rows = [
        ("valid message", valid, None, Want::Read {
            pairs: &[
                ("Wuji-Change-Id", "kzlymxnwovpuqtrssrtqupvowxnymlzk"),
                ("Wuji-Request", "r1"),
                ("Wuji-Zone", "core"),
            ],
            change_id: "kzlymxnwovpuqtrssrtqupvowxnymlzk",
            request: "r1",
            zone: "core",
        }),
        ("malformed change ID", "squash\n\nWuji-Change-Id: abc\n", None, Want::ChangeId { text: "abc" }),
        ("git fails", valid, Some(failure.clone()), Want::Git(failure)),
    ];
    for (case, message, fail, want) in rows {
        let git = GitMemory::new("/repo");
        if let Some(error) = fail {
            git.fail_once("trailers", error);
        }
        match (want, super::read_wuji_trailer_pairs(&git, message)) {
            (Want::Read { pairs, change_id, request, zone }, Ok((got, trailers))) => {
                let got: Vec<(&str, &str)> = got.iter().map(|(key, value)| (key.as_str(), value.as_str())).collect();
                assert_eq!(got, pairs, "{case}");
                assert_eq!(trailers.change_id.as_ref().map(ChangeId::as_str), Some(change_id), "{case}");
                assert_eq!(trailers.request.as_deref(), Some(request), "{case}");
                assert_eq!(trailers.zone.as_deref(), Some(zone), "{case}");
            }
            (Want::ChangeId { text }, Err(WujiTrailerError::ChangeId(ChangeIdError::Malformed { text: got, .. }))) => {
                assert_eq!(got, text, "{case}");
            }
            (Want::Git(error), Err(WujiTrailerError::Git(got))) => assert_eq!(got, error, "{case}"),
            (_, got) => panic!("{case}: {got:?}"),
        }
    }
}
