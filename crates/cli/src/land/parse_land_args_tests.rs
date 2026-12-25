// codechi:test rit
//! parse_land_args: one full commit id, optionally `--resolution <commit>`, and each word or word count it refuses;
//! a change ID is refused with the way to find its commit.

use wuji_types::Oid;

use super::{parse_land_args, LandWords};

const SHA1: &str = "abcdef0123456789abcdef0123456789abcdef01";
const SHA256: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const OTHER: &str = "1111111111111111111111111111111111111111";
const CHANGE: &str = "kkkkllllmmmmnnnnooooppppqqqqrrrr";

fn parse(words: &[&str]) -> Result<LandWords, String> {
    parse_land_args(&words.iter().map(ToString::to_string).collect::<Vec<_>>())
}

fn words(commit: &str, resolution: Option<&str>) -> Result<LandWords, String> {
    Ok(LandWords { commit: Oid::parse(commit).unwrap(), resolution: resolution.map(|word| Oid::parse(word).unwrap()) })
}

fn refused(reason: &str) -> Result<LandWords, String> {
    Err(reason.to_string())
}

#[test]
fn parse_land_args_reads_or_refuses_each_word() {
    let rows: Vec<(Vec<&str>, Result<LandWords, String>)> = vec![
        (vec![SHA1], words(SHA1, None)),
        (vec![SHA256], words(SHA256, None)),
        (vec![SHA1, "--resolution", OTHER], words(SHA1, Some(OTHER))),
        (vec![SHA1, "--resolution", SHA256], words(SHA1, Some(SHA256))),
        (vec![], refused("land needs the squash's commit id")),
        (vec![SHA1, "--now"], refused("unexpected word \"--now\" after the commit")),
        (vec![SHA1, "x", "y"], refused("unexpected word \"x\" after the commit")),
        (vec![SHA1, "--resolution", OTHER, "x"], refused("unexpected word \"x\" after the commit")),
        (vec![SHA1, "--resolution"], refused("--resolution needs the resolution's commit id")),
        (
            vec![SHA1, "--resolution", OTHER, "--resolution", OTHER],
            refused("--resolution is given twice"),
        ),
        (vec![SHA1, "--resolution", OTHER, "--resolution"], refused("--resolution is given twice")),
        (
            vec![SHA1, "--resolution", "HEAD"],
            refused("\"HEAD\" is not a full commit id (40 or 64 lowercase hex characters)"),
        ),
        (
            vec![SHA1, "--resolution", CHANGE],
            refused(
                "\"kkkkllllmmmmnnnnooooppppqqqqrrrr\" is not a full commit id (40 or 64 lowercase hex characters)",
            ),
        ),
        (
            vec![CHANGE],
            refused(
                "\"kkkkllllmmmmnnnnooooppppqqqqrrrr\" is a change ID; land takes the squash's commit id only (find it \
                 with ccwuji would-merge kkkkllllmmmmnnnnooooppppqqqqrrrr --actor <name>)",
            ),
        ),
        (vec!["HEAD"], refused("\"HEAD\" is not a full commit id (40 or 64 lowercase hex characters)")),
        (vec!["abc1234"], refused("\"abc1234\" is not a full commit id (40 or 64 lowercase hex characters)")),
        (
            vec!["ABCDEF0123456789ABCDEF0123456789ABCDEF01"],
            refused(
                "\"ABCDEF0123456789ABCDEF0123456789ABCDEF01\" is not a full commit id (40 or 64 lowercase hex \
                 characters)",
            ),
        ),
        (
            vec!["kkkkllllmmmmnnnnooooppppqqqqrrr"],
            refused("\"kkkkllllmmmmnnnnooooppppqqqqrrr\" is not a full commit id (40 or 64 lowercase hex characters)"),
        ),
    ];
    for (input, expected) in rows {
        assert_eq!(parse(&input), expected, "{input:?}");
    }
}
