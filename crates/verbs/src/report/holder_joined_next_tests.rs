// codechi:test zut
use super::Holder;

#[test]
fn joined_next_names_the_holder() {
    let rows = [
        (Holder::Request, "nothing to do: the request is on the zone"),
        (Holder::Checkout, "nothing to do: the checkout is on its parent"),
    ];
    for (holder, words) in rows {
        assert_eq!(holder.joined_next(), words, "{holder:?}");
    }
}
