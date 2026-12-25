pub fn case_titles() -> [(u8, &'static str); 7] {
    [(1, "two sparse checkouts sharing dependencies"), (2, "either order, A first"),
     (3, "either order, B first"), (4, "immediate parent only"),
     (5, "an attached parent is refused"), (6, "publishing the parent"), (7, "facts only")]
}
