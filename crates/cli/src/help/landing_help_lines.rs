const STEPS: [&str; 7] = [
    "1. Set up once: ccwuji init --origin main --integration integration --remote origin --zone <zone>=<path>... \
     --actor <you>, then ccwuji guard install --actor <you>.",
    "2. One folder per zone: ccwuji folder zone <zone> <path> --actor <you>.",
    "3. One folder per piece of work, handed to an agent: ccwuji folder request <zone> <request> <path> --paths \
     <path>... --actor <you>. The agent then runs only its agent verbs.",
    "4. Review a zone's work as one change: ccwuji squash <zone> --actor <you>; read it, and record your review in \
     your own records.",
    "5. Land it: ccwuji would-merge <change ID> --actor <you>, then ccwuji land <commit> --actor <you>.",
    "6. Publish, once your own checks allow it: ccwuji publish --actor <you>; ccwuji after-publish <zone> --actor \
     <you>.",
    "7. When something goes wrong: a landing to take out, ccwuji back-out --actor <you>; a ref in the wrong place, \
     ccwuji log then ccwuji restore <op id> <ref> --actor <you>; a command killed part way, run it again; another \
     machine's work, ccwuji backup and ccwuji restore-backup <host>.",
];

pub fn landing_help_lines() -> Vec<String> {
    STEPS.iter().map(|step| (*step).to_string()).collect()
}
