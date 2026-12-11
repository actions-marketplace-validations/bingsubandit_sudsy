//! `sudsy init --from <tool>`: each directory under `tests/fixtures/init/` holds one tool's config
//! files (the directory name is the `--from` value). The generated `sudsy.yaml` and the report
//! are snapshots, and the config must load. Debug builds also check every mapping against the
//! parity catalog while migrating.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/init")
}

fn sudsy(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sudsy"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn copy_fixture(tool: &str) -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    for file in fs::read_dir(root().join(tool)).unwrap() {
        let path = file.unwrap().path();
        fs::copy(&path, t.path().join(path.file_name().unwrap())).unwrap();
    }
    t
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

#[test]
fn every_tool_fixture_migrates_to_a_loadable_config() {
    let mut tools = 0;
    for dir in fs::read_dir(root()).unwrap() {
        let tool = dir.unwrap().file_name().to_string_lossy().into_owned();
        let t = copy_fixture(&tool);
        let out = sudsy(t.path(), &["init", "--from", &tool]);
        assert_eq!(out.status.code(), Some(0), "{tool}: {}", text(&out.stderr));
        let yaml = fs::read_to_string(t.path().join("sudsy.yaml")).unwrap();
        insta::assert_snapshot!(tool.clone(), format!("{yaml}---\n{}", text(&out.stdout)));
        let printed = sudsy(t.path(), &["config", "print"]);
        assert_eq!(
            printed.status.code(),
            Some(0),
            "{tool}: {}",
            text(&printed.stderr)
        );
        tools += 1;
    }
    assert_eq!(tools, 12);
}

#[test]
fn an_existing_config_is_kept_without_force() {
    let t = copy_fixture("csharpier");
    fs::write(t.path().join("sudsy.yaml"), "analysis: fast\n").unwrap();
    let out = sudsy(t.path(), &["init", "--from", "csharpier"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        fs::read_to_string(t.path().join("sudsy.yaml")).unwrap(),
        "analysis: fast\n"
    );
    let out = sudsy(t.path(), &["init", "--from", "csharpier", "--force"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(
        fs::read_to_string(t.path().join("sudsy.yaml"))
            .unwrap()
            .contains("csharpier-compat")
    );
}

#[test]
fn a_javascript_eslint_config_is_refused_with_an_explanation() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("eslint.config.js"), "export default [];\n").unwrap();
    let out = sudsy(t.path(), &["init", "--from", "eslint-jsonc"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        text(&out.stderr).contains("eslint.config.js is JavaScript"),
        "{}",
        text(&out.stderr)
    );
    assert!(!t.path().join("sudsy.yaml").exists());
}

#[test]
fn a_javascript_stylelint_config_is_refused_with_an_explanation() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("stylelint.config.js"), "export default {};\n").unwrap();
    let out = sudsy(t.path(), &["init", "--from", "stylelint"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        text(&out.stderr).contains("stylelint.config.js is JavaScript"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn a_missing_oversized_or_broken_config_is_an_error() {
    let t = tempfile::tempdir().unwrap();
    assert_eq!(
        sudsy(t.path(), &["init", "--from", "yamllint"])
            .status
            .code(),
        Some(2)
    );
    fs::write(t.path().join(".yamllint"), "rules: [unterminated\n").unwrap();
    let out = sudsy(t.path(), &["init", "--from", "yamllint"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        text(&out.stderr).contains(".yamllint"),
        "{}",
        text(&out.stderr)
    );
    fs::write(t.path().join(".yamllint"), "#".repeat(2 << 20)).unwrap();
    let out = sudsy(t.path(), &["init", "--from", "yamllint"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("limit"), "{}", text(&out.stderr));
}

#[test]
fn ruff_reads_ruff_toml_before_pyproject_and_the_most_specific_selector_wins() {
    let t = tempfile::tempdir().unwrap();
    let run = || sudsy(t.path(), &["init", "--from", "ruff", "--force"]);
    assert_eq!(run().status.code(), Some(2));
    fs::write(t.path().join("pyproject.toml"), "[tool.ruff\n").unwrap();
    let out = run();
    assert_eq!(out.status.code(), Some(2));
    assert!(
        text(&out.stderr).contains("pyproject.toml"),
        "{}",
        text(&out.stderr)
    );
    fs::write(
        t.path().join("pyproject.toml"),
        "[tool.ruff]\nline-length = 70\n",
    )
    .unwrap();
    // `ignore F` turns the F rules off, but `F841` is the more specific selector: it stays on.
    let toml = "line-length = 120\n[lint]\nignore = [\"F\"]\nextend-select = [\"F841\"]\n";
    fs::write(t.path().join("ruff.toml"), toml).unwrap();
    let out = run();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let yaml = fs::read_to_string(t.path().join("sudsy.yaml")).unwrap();
    assert!(yaml.contains("line_width: 120"), "{yaml}");
    assert!(yaml.contains("unused-import: \"off\""), "{yaml}");
    assert!(!yaml.contains("unused-variable"), "{yaml}");
}

#[test]
fn write_editorconfig_appends_once() {
    let t = copy_fixture("csharpier");
    let out = sudsy(
        t.path(),
        &["init", "--from", "csharpier", "--write-editorconfig"],
    );
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let first = fs::read_to_string(t.path().join(".editorconfig")).unwrap();
    assert!(first.contains("dotnet_diagnostic.IDE0055.severity = none"));
    let out = sudsy(
        t.path(),
        &[
            "init",
            "--from",
            "csharpier",
            "--force",
            "--write-editorconfig",
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        fs::read_to_string(t.path().join(".editorconfig")).unwrap(),
        first
    );
    let out = sudsy(
        t.path(),
        &["init", "--from", "yamllint", "--write-editorconfig"],
    );
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn agents_sets_up_hooks_mcp_and_skill_and_writes_no_instruction_file() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path();
    // Alone: no sudsy.yaml, and nothing in AGENTS.md or CLAUDE.md.
    fs::write(dir.join("AGENTS.md"), "# Mine\n").unwrap();
    assert!(sudsy(dir, &["init", "--agents"]).status.success());
    assert!(!dir.join("sudsy.yaml").exists() && !dir.join("CLAUDE.md").exists());
    assert_eq!(
        fs::read_to_string(dir.join("AGENTS.md")).unwrap(),
        "# Mine\n"
    );
    // The Claude Code hooks.
    let settings = fs::read_to_string(dir.join(".claude/settings.json")).unwrap();
    assert!(
        settings.contains("\"Edit|Write|MultiEdit\"")
            && settings.contains("hook post-edit\"")
            && settings.contains("hook stop\""),
        "{settings}"
    );
    // And the MCP server, pinned when `sudsy` is not on the PATH (the test's environment).
    let servers = fs::read_to_string(dir.join(".mcp.json")).unwrap();
    let v: serde_json::Value = serde_json::from_str(&servers).unwrap();
    let args = v["mcpServers"]["sudsy"]["args"].as_array().unwrap();
    assert_eq!(args.last().unwrap(), "mcp", "{servers}");
    assert!(!servers.contains("@latest"), "{servers}");
    // The skill says what the hooks do and the one command without them.
    let skill = fs::read_to_string(dir.join(".claude/skills/sudsy/SKILL.md")).unwrap();
    assert!(
        skill.contains("sudsy fix --unsafe") && skill.contains("lint each edit"),
        "{skill}"
    );
    // Again: unchanged.
    assert!(sudsy(dir, &["init", "--agents"]).status.success());
    assert_eq!(
        fs::read_to_string(dir.join(".claude/settings.json")).unwrap(),
        settings
    );
    assert_eq!(fs::read_to_string(dir.join(".mcp.json")).unwrap(), servers);
    // Settings the user has stay; they are merged.
    let t = tempfile::tempdir().unwrap();
    fs::create_dir(t.path().join(".claude")).unwrap();
    let mine = "{\n  \"model\": \"x\"\n}\n";
    fs::write(t.path().join(".claude/settings.json"), mine).unwrap();
    assert!(sudsy(t.path(), &["init", "--agents"]).status.success());
    let merged = fs::read_to_string(t.path().join(".claude/settings.json")).unwrap();
    assert!(
        merged.starts_with("{\n  \"model\": \"x\",\n  \"hooks\": {")
            && merged.contains("hook stop"),
        "{merged}"
    );
}

#[test]
fn init_without_agents_flag_writes_no_instruction_file() {
    let t = tempfile::tempdir().unwrap();
    assert!(sudsy(t.path(), &["init"]).status.success());
    assert!(t.path().join("sudsy.yaml").exists());
    assert!(!t.path().join("AGENTS.md").exists() && !t.path().join("CLAUDE.md").exists());
}

/// A small repository with several languages, tool configs and a `.vscode` folder.
fn mixed() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    for (name, text) in [
        ("src/a.py", "print('x')\n"),
        ("src/b.py", "print('y')\n"),
        ("src/c.js", "let a = 1;\n"),
        ("data.json", "{\"a\": 1}\n"),
        ("cfg.yaml", "a: 1\n"),
        (".github/workflows/ci.yml", "name: ci\non: push\njobs: {}\n"),
        ("README.md", "# hi\n"),
        (".prettierrc", "{ \"printWidth\": 100, \"tabWidth\": 4 }\n"),
        (".yamllint", "extends: default\n"),
        (".vscode/settings.json", "{}\n"),
    ] {
        let path = t.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    t
}

/// Every answer combination the tests cover leaves a config that loads and a `check` that runs
/// (exit 0 or 1: findings are fine, a config error or a failed file is exit 2).
#[test]
fn every_tested_combination_leaves_a_config_that_checks() {
    let cases: [&[&str]; 5] = [
        &["--yes"],
        &["--yes", "--preset", "json/biome", "--preset", "python/ruff"],
        &[
            "--yes",
            "--from",
            "prettier",
            "--preset",
            "yaml/prettier-compat",
        ],
        &["--yes", "--from", "yamllint", "--from", "prettier"],
        &["--yes", "--vscode", "--ci", "--agents"],
    ];
    for case in cases {
        let t = mixed();
        let mut args = vec!["init"];
        args.extend(case);
        let out = sudsy(t.path(), &args);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{case:?}: {}",
            text(&out.stderr)
        );
        let printed = sudsy(t.path(), &["config", "print"]);
        assert_eq!(
            printed.status.code(),
            Some(0),
            "{case:?}: {}",
            text(&printed.stderr)
        );
        let checked = sudsy(t.path(), &["check"]);
        let code = checked.status.code();
        assert!(
            code == Some(0) || code == Some(1),
            "{case:?}: {}",
            text(&checked.stderr)
        );
        let report = text(&checked.stdout);
        assert!(
            !report
                .lines()
                .any(|l| l.contains("workflows/sudsy.yml") && l.contains(": error[")),
            "{case:?}: {report}"
        );
    }
}

#[test]
fn init_never_overwrites_a_file_and_a_refused_run_writes_nothing() {
    let t = mixed();
    let dir = t.path();
    fs::create_dir_all(dir.join(".github/workflows")).unwrap();
    fs::write(dir.join(".github/workflows/sudsy.yml"), "mine: 1\n").unwrap();
    fs::write(
        dir.join(".vscode/extensions.json"),
        "// mine\n{ \"recommendations\": [] }\n",
    )
    .unwrap();
    fs::write(dir.join("AGENTS.md"), "# Mine\n").unwrap();
    let out = sudsy(dir, &["init", "--yes", "--vscode", "--ci", "--agents"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let read = |p: &str| fs::read_to_string(dir.join(p)).unwrap();
    assert_eq!(read(".github/workflows/sudsy.yml"), "mine: 1\n");
    assert_eq!(
        read(".vscode/extensions.json"),
        "// mine\n{ \"recommendations\": [] }\n"
    );
    assert_eq!(read("AGENTS.md"), "# Mine\n");
    assert!(read(".claude/skills/sudsy/SKILL.md").contains("name: sudsy"));
    // The settings file was plain JSON: merged, with the extension as formatter per language.
    assert!(read(".vscode/settings.json").contains("sudsy.sudsy"));
    // An existing config stops the run before anything else is written.
    let t = mixed();
    fs::write(t.path().join("sudsy.yaml"), "analysis: fast\n").unwrap();
    let out = sudsy(t.path(), &["init", "--yes", "--vscode", "--ci", "--agents"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        fs::read_to_string(t.path().join("sudsy.yaml")).unwrap(),
        "analysis: fast\n"
    );
    assert!(
        !t.path().join(".github/workflows/sudsy.yml").exists()
            && !t.path().join(".mcp.json").exists()
    );
}

#[test]
fn without_a_terminal_init_writes_the_starter_only() {
    let t = mixed();
    assert!(sudsy(t.path(), &["init"]).status.success());
    assert_eq!(
        fs::read_to_string(t.path().join("sudsy.yaml")).unwrap(),
        "# https://github.com/bingsubandit/sudsy\nextends: []   # e.g. preset:python/ruff\n"
    );
    assert!(
        !t.path().join(".claude").exists()
            && !t.path().join(".github/workflows/sudsy.yml").exists()
    );
}

/// The files `init` writes pass Sudsy's formatter with the config it just wrote, and an edited
/// JSON file keeps the user's key order and indentation.
#[test]
fn written_files_are_formatted_and_user_json_keeps_its_order() {
    let t = mixed();
    let user = "{\n\t\"z.last\": 1,\n\t\"a.first\": [\n\t\t\"x\"\n\t]\n}\n";
    fs::write(t.path().join(".vscode/settings.json"), user).unwrap();
    fs::write(
        t.path().join(".vscode/extensions.json"),
        "{\n\t\"recommendations\": [\n\t\t\"b.b\"\n\t]\n}\n",
    )
    .unwrap();
    let out = sudsy(
        t.path(),
        &[
            "init", "--yes", "--from", "yamllint", "--from", "prettier", "--vscode", "--ci",
            "--agents",
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let settings = fs::read_to_string(t.path().join(".vscode/settings.json")).unwrap();
    assert!(
        settings.starts_with("{\n\t\"z.last\": 1,\n\t\"a.first\": [\n\t\t\"x\"\n\t],\n\t\"["),
        "{settings}"
    );
    let ext = fs::read_to_string(t.path().join(".vscode/extensions.json")).unwrap();
    assert_eq!(
        ext,
        "{\n\t\"recommendations\": [\n\t\t\"b.b\",\n\t\t\"sudsy.sudsy\"\n\t]\n}\n"
    );
    for file in [
        "sudsy.yaml",
        ".claude/skills/sudsy/SKILL.md",
        ".github/workflows/sudsy.yml",
    ] {
        if t.path().join(file).exists() {
            let checked = sudsy(t.path(), &["format", "--check", file]);
            assert_eq!(
                checked.status.code(),
                Some(0),
                "{file}: {}",
                text(&checked.stdout)
            );
        }
    }
}

/// With configs of other tools found, `--yes` keeps their settings and says what it found.
#[test]
fn yes_keeps_the_settings_of_the_tools_found() {
    let t = mixed();
    let out = sudsy(t.path(), &["init", "--yes"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let said = text(&out.stderr);
    assert!(
        said.contains("Found: ") && said.contains("python 2"),
        "{said}"
    );
    let yaml = fs::read_to_string(t.path().join("sudsy.yaml")).unwrap();
    assert!(
        yaml.contains("preset:yaml/yamllint") && yaml.contains("line_width: 100"),
        "{yaml}"
    );
}

/// Where nothing is found the config holds Sudsy's defaults.
#[test]
fn yes_with_no_tool_config_writes_no_style() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("a.py"), "x = 1\n").unwrap();
    let out = sudsy(t.path(), &["init", "--yes"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let yaml = fs::read_to_string(t.path().join("sudsy.yaml")).unwrap();
    assert!(
        !yaml.contains("extends") && !yaml.contains("format"),
        "{yaml}"
    );
}

#[test]
fn a_javascript_config_without_the_tool_installed_keeps_the_message_and_runs_nothing() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("eslint.config.js"), "export default [];\n").unwrap();
    fs::write(t.path().join("a.js"), "let a = 1;\n").unwrap();
    for flags in [&["--yes"][..], &["--yes", "--run-tools"]] {
        let mut args = vec!["init"];
        args.extend(flags);
        let out = sudsy(t.path(), &args);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let said = text(&out.stderr);
        assert!(
            said.contains("eslint.config.js is JavaScript and cannot be read without running it")
                && !said.contains("Running"),
            "{said}"
        );
        fs::remove_file(t.path().join("sudsy.yaml")).unwrap();
    }
    // `--from` without the flag fails as before; with it and no tool installed, too.
    let out = sudsy(t.path(), &["init", "--from", "eslint", "--run-tools"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("eslint.config.js is JavaScript"));
}

/// Scripts in place of the tools, printing what the real ones printed for the fixture project
/// (`tests/fixtures/init-resolved/`: ESLint 9, stylelint 16, Prettier 3). `node` is a script too.
#[cfg(unix)]
#[test]
fn run_tools_reads_javascript_configs_through_the_installed_tools() {
    use std::os::unix::fs::PermissionsExt;
    let resolved = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/init-resolved");
    let t = tempfile::tempdir().unwrap();
    let dir = t.path();
    let script = |path: &Path, body: String| {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    };
    let r = |name: &str| resolved.join(name).display().to_string();
    for (name, config) in [
        ("eslint", "eslint.config.js"),
        ("stylelint", "stylelint.config.js"),
        ("prettier", "prettier.config.js"),
    ] {
        fs::write(dir.join(config), "module.exports = {};\n").unwrap();
        let print = match name {
            "eslint" => format!(
                "case \"$2\" in *.json) cat {};; *) cat {};; esac",
                r("eslint-json.json"),
                r("eslint-js.json")
            ),
            "stylelint" => format!("cat {}", r("stylelint.json")),
            _ => String::new(),
        };
        script(
            &dir.join("node_modules/.bin").join(name),
            format!("#!/bin/sh\necho {name} >> ran\n{print}\n"),
        );
    }
    let bin = dir.join("fakebin");
    script(
        &bin.join("node"),
        format!("#!/bin/sh\necho node >> ran\ncat {}\n", r("prettier.json")),
    );
    for (file, body) in [
        ("src/a.js", "let a = 1;\n"),
        ("data.json", "{}\n"),
        ("src/a.css", "a {}\n"),
    ] {
        fs::create_dir_all(dir.join(file).parent().unwrap()).unwrap();
        fs::write(dir.join(file), body).unwrap();
    }
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_sudsy"))
            .args(args)
            .env(
                "PATH",
                format!("{}:{}", bin.display(), std::env::var("PATH").unwrap()),
            )
            .current_dir(dir)
            .output()
            .unwrap()
    };
    // `--yes` alone runs nothing.
    let out = run(&["init", "--yes"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(!dir.join("ran").exists(), "{}", text(&out.stderr));
    fs::remove_file(dir.join("sudsy.yaml")).unwrap();
    // With the flag every tool runs once per file and its settings are in the config.
    let out = run(&["init", "--yes", "--run-tools"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let ran = fs::read_to_string(dir.join("ran")).unwrap();
    assert_eq!(ran.matches("eslint").count(), 2, "{ran}");
    assert!(ran.contains("stylelint") && ran.contains("node"), "{ran}");
    let yaml = fs::read_to_string(dir.join("sudsy.yaml")).unwrap();
    assert!(yaml.contains("line_width: 100"), "{yaml}");
    // The default lint set leaves the tools' rules out; the answers decide (unit tests).
    let said = text(&out.stderr);
    assert!(
        said.contains("Running eslint to read eslint.config.js")
            && !said.contains("Cannot migrate"),
        "{said}"
    );
    let printed = sudsy(dir, &["config", "print"]);
    assert_eq!(printed.status.code(), Some(0), "{}", text(&printed.stderr));
}
