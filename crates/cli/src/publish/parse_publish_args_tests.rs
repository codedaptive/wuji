// codechi:test zit
//! parse_publish_args: no word pushes without catching up, --no-push does not push, --catch-up catches up, both
//! together are accepted; a doubled --no-push or --catch-up, or any other word, is refused, naming the word.

use super::{parse_publish_args, PublishWords};

#[test]
fn publish_words_give_push_and_catch_up_or_the_reason() {
    let words = |push, catch_up| Ok(PublishWords { push, catch_up });
    let rows: [(&[&str], Result<PublishWords, &str>); 10] = [
        (&[], words(true, false)),
        (&["--no-push"], words(false, false)),
        (&["--catch-up"], words(true, true)),
        (&["--no-push", "--catch-up"], words(false, true)),
        (&["--catch-up", "--no-push"], words(false, true)),
        (&["--no-push", "--no-push"], Err("--no-push is given twice")),
        (&["--catch-up", "--catch-up"], Err("--catch-up is given twice")),
        (&["now"], Err("unexpected word \"now\"")),
        (&["--no-push", "now"], Err("unexpected word \"now\"")),
        (&["--push"], Err("unexpected word \"--push\"")),
    ];
    for (rest, expected) in rows {
        let rest = rest.iter().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(parse_publish_args(&rest), expected.map_err(ToString::to_string), "{rest:?}");
    }
}
