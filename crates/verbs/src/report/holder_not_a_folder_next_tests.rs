// codechi:test zut
use super::Holder;

#[test]
fn not_a_folder_next_names_the_holder() {
    let rows = [
        (Holder::Request, "ask the zone coordinator for a new request folder"),
        (Holder::Checkout, "make the checkout again with ccwuji folder new"),
    ];
    for (holder, words) in rows {
        assert_eq!(holder.not_a_folder_next(), words, "{holder:?}");
    }
}
