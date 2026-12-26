// codechi:test zut
use super::Holder;

#[test]
fn branch_names_the_holder() {
    let rows = [
        (Holder::Request, "the request's branch"),
        (Holder::Checkout, "the checkout's branch"),
    ];
    for (holder, words) in rows {
        assert_eq!(holder.branch(), words, "{holder:?}");
    }
}
