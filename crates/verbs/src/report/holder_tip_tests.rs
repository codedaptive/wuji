// codechi:test zut
use super::Holder;

#[test]
fn tip_names_the_holder() {
    let rows = [
        (Holder::Request, "the request tip"),
        (Holder::Checkout, "the checkout's tip"),
    ];
    for (holder, words) in rows {
        assert_eq!(holder.tip(), words, "{holder:?}");
    }
}
