// codechi:test zut

use super::dash_led;

#[test]
fn only_a_word_starting_with_a_dash_is_dash_led() {
    let rows = [("-x", true), ("--remote", true), ("origin", false), ("", false), ("a-b", false)];
    for (word, expected) in rows {
        assert_eq!(dash_led(word), expected, "{word:?}");
    }
}
