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

#[test]
#[ignore = "acceptance: make accept"]
fn standalone_drive() {
    let block = steps::run_step(&steps::STANDALONE, &|name| std::env::var_os(name));
    println!("{}", report::format_report("standalone", std::slice::from_ref(&block)));
    assert_eq!(block.verdict, report::Verdict::Pass);
}
