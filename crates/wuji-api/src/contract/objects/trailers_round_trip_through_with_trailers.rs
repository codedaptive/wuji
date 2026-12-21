use crate::GitObjects;

pub fn trailers_round_trip_through_with_trailers<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let trailers = vec![("Change".into(), "one".into()), ("Topic".into(), "two".into())];
    let message = g.with_trailers("subject\n", &trailers).unwrap();
    assert_eq!(g.trailers(&message).unwrap(), trailers);
}
