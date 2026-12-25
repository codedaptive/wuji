mod agent;
mod disk;
mod flow;
mod guard;
mod json;
mod kill;
mod report;
mod stage;
mod standalone;
mod steps;
mod world;

/// One case for the whole drive, so the report holds every step's block in one file: each step still runs in its
/// own world, and a failing or panicking step does not stop the next.
#[test]
#[ignore = "acceptance: make accept"]
fn done_list() {
    let (path, passed) = steps::run_drive();
    assert!(passed, "the acceptance drive did not pass; the report is at {}", path.display());
}
