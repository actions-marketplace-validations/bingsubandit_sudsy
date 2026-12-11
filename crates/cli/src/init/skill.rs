//! The agent skill `sudsy init` adds with the agent step: `<folder>/sudsy/SKILL.md` for every
//! project skill folder in `TARGETS`, what an agent needs to fix or silence a finding, change
//! `sudsy.yaml` or write a rule (`skill.md`, whose tagged fences `tests/init.rs` runs). Written
//! once; a file that is there is the project's and is left alone.

use super::editor;
use super::plan::Plan;
use std::path::Path;

/// A project skill folder, the tools that read it and the project entries that show one of them
/// is used (none: always written). Sources and dates: docs/ai/config/cli.md.
struct Target {
    folder: &'static str,
    tools: &'static str,
    markers: &'static [&'static str],
}

const TARGETS: &[Target] = &[
    Target {
        folder: ".claude/skills",
        tools: "Claude Code",
        markers: &[],
    },
    Target {
        folder: ".agents/skills",
        tools: "Codex, Cursor, Devin, Gemini CLI, Kiro CLI, OpenClaw, OpenCode, Pi, Windsurf",
        markers: &[],
    },
    Target {
        folder: ".cline/skills",
        tools: "Cline",
        markers: &[".cline", ".clinerules"],
    },
    Target {
        folder: ".kiro/skills",
        tools: "Kiro",
        markers: &[".kiro"],
    },
];

const TEMPLATE: &str = include_str!("skill.md");

/// The text of the skill file: its links name the tag of this version.
pub fn text() -> String {
    TEMPLATE.replace("@VERSION@", env!("CARGO_PKG_VERSION"))
}

/// The folders of the always-written skills, for the interactive question.
pub fn always() -> String {
    TARGETS
        .iter()
        .filter(|t| t.markers.is_empty())
        .map(|t| t.folder)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Adds the skill file of every folder whose tool is in use to `plan`, or a note that it is there.
pub fn add(dir: &Path, plan: &mut Plan) {
    let used = |t: &&Target| t.markers.is_empty() || t.markers.iter().any(|m| dir.join(m).exists());
    for t in TARGETS.iter().filter(used) {
        let file = format!("{}/sudsy/SKILL.md", t.folder);
        if dir.join(&file).exists() {
            plan.notes.push(format!("{file} already exists"));
        } else {
            let what = format!(
                "agent skill for {}: sudsy.yaml, suppressions, rules",
                t.tools
            );
            editor::push(dir, plan, &file, text(), &what);
        }
    }
}
