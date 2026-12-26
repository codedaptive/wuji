// codechi:test zut
use super::Holder;

#[test]
fn owner_names_the_holder() {
    let rows = [
        (Holder::Request, "this request"),
        (Holder::Checkout, "this checkout"),
    ];
    for (holder, words) in rows {
        assert_eq!(holder.owner(), words, "{holder:?}");
    }
}
