use super::HarnessSpec;

pub const HARNESSES: &[HarnessSpec] = &[
    HarnessSpec { name: "claude", folder: ".claude", skills: ".claude/skills" },
    HarnessSpec { name: "codex", folder: ".codex", skills: ".agents/skills" },
    HarnessSpec { name: "grok", folder: ".grok", skills: ".grok/skills" },
];
