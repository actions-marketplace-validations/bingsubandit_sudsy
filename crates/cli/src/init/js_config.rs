//! JavaScript configs of other tools (`eslint.config.js`, `stylelint.config.js`,
//! `prettier.config.js`) cannot be parsed. With the user's consent the tool installed in the
//! repository (`node_modules/.bin/<tool>`) resolves the config for one file of each language the
//! migrator covers, and the resolved JSON goes through the migrator of the JSON configs.

use super::out::Out;
use super::prompt::Prompter;
use super::world::{Found, World};
use super::{Tool, eslint, prettier, stylelint, tool_name};
use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Map, Value};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// A tool run for a resolved config is stopped after this long.
const TIMEOUT: Duration = Duration::from_secs(60);
/// What of its output is read.
const MAX_OUTPUT: u64 = 16 << 20;
/// Resolves the options of one file; `process.argv[1]` is the file.
const PRETTIER_SCRIPT: &str = "require('prettier').resolveConfig(process.argv[1]).then(c => console.log(JSON.stringify(c ?? null)))";

/// A tool's config is JavaScript: only running the tool reads it.
#[derive(Debug)]
pub struct JsConfig {
    pub tool: Tool,
    pub file: String,
    /// What the user is told when it is not read.
    pub message: String,
}

impl JsConfig {
    pub fn error(tool: Tool, file: &Path, hand: &str) -> anyhow::Error {
        let file = file.display().to_string();
        let message = format!("{file} is JavaScript and cannot be read without running it; {hand}");
        JsConfig {
            tool,
            file,
            message,
        }
        .into()
    }
}

impl std::fmt::Display for JsConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for JsConfig {}

/// The executable of `tool` in the repository's `node_modules`, if it is installed.
pub fn installed(dir: &Path, tool: Tool) -> Option<PathBuf> {
    let name = match tool {
        Tool::Eslint => "eslint",
        Tool::Stylelint => "stylelint",
        Tool::Prettier => "prettier",
        _ => return None,
    };
    let file = if cfg!(windows) {
        format!("{name}.cmd")
    } else {
        name.to_string()
    };
    let path = dir.join("node_modules/.bin").join(file);
    path.is_file().then_some(path)
}

/// Reads the JavaScript configs whose tool is installed: `run` (`--run-tools`) says yes, `yes`
/// (`--yes`) says no, otherwise the user is asked. A config that is not read keeps its message
/// in `world.problems`; one that fails is reported there with the reason.
pub fn resolve(
    world: &mut World,
    dir: &Path,
    run: bool,
    yes: bool,
    p: &mut dyn Prompter,
) -> Result<()> {
    for config in std::mem::take(&mut world.js) {
        let name = tool_name(config.tool);
        if installed(dir, config.tool).is_none() {
            continue;
        }
        let go = run
            || !yes
                && p.confirm(
                    &format!("{} is JavaScript: run your {name} to read it?", config.file),
                    true,
                )?;
        if !go {
            continue;
        }
        p.say(&format!("Running {name} to read {}...", config.file));
        let slot = world.problems.iter().position(|m| *m == config.message);
        match read(&config, world, dir) {
            Ok(found) => {
                // Every tool that reads this file (ESLint, html-eslint) is told the same.
                let prefix = format!("{} is JavaScript", config.file);
                world.problems.retain(|m| !m.starts_with(&prefix));
                if !found.out.is_empty() {
                    world.tools.push(found);
                }
            }
            Err(e) => {
                let text = format!("{}: {e:#}", config.file);
                match slot {
                    Some(at) => world.problems[at] = text,
                    None => world.problems.push(text),
                }
            }
        }
    }
    Ok(())
}

/// Runs the tool for `config` and maps what it resolved.
pub fn read(config: &JsConfig, world: &World, dir: &Path) -> Result<Found> {
    let tool = config.tool;
    let bin = installed(dir, tool)
        .ok_or_else(|| anyhow!("{} is not installed in node_modules", tool_name(tool)))?;
    let mut out = Out::new(match tool {
        Tool::Eslint => "eslint",
        Tool::Stylelint => "stylelint",
        _ => "prettier",
    });
    match tool {
        Tool::Eslint => {
            eslint::migrate(&eslint_config(&bin, world, dir)?, &mut out)?;
            out.ignore_file(eslint::IGNORE_FILE)?;
        }
        Tool::Stylelint => {
            stylelint::migrate(&stylelint_config(&bin, world, dir)?, &mut out)?;
            out.ignore_file(stylelint::IGNORE_FILE)?;
        }
        _ => {
            prettier::migrate(&prettier_config(world, dir)?, &mut out)?;
            out.ignore_file(".prettierignore")?;
        }
    }
    out.note(format!(
        "{} was read by running {}",
        config.file,
        tool_name(tool)
    ));
    Ok(Found {
        tool,
        name: tool_name(tool),
        source: format!("{} (resolved by {})", config.file, tool_name(tool)),
        out,
    })
}

/// A script or TypeScript file for the core and typescript-eslint rules, and a JSON file for the
/// `jsonc/` rules when the plugin is configured: one `rules` object of the legacy form.
fn eslint_config(bin: &Path, world: &World, dir: &Path) -> Result<Value> {
    let script = *world.samples("js", 1).first().ok_or_else(|| {
        anyhow!("no JavaScript or TypeScript file was found to resolve the config for")
    })?;
    let resolved = print_config(bin, dir, script)?;
    let mut rules: Map<String, Value> = rules_of(&resolved)
        .filter(|(name, _)| !name.starts_with("jsonc/"))
        .map(|(n, v)| (n.clone(), v.clone()))
        .collect();
    let has_jsonc = resolved
        .get("plugins")
        .and_then(Value::as_array)
        .is_some_and(|p| {
            p.iter()
                .any(|n| n.as_str().is_some_and(|n| n.starts_with("jsonc")))
        });
    if has_jsonc && let Some(json) = world.samples("json", 1).first() {
        let resolved = print_config(bin, dir, json)?;
        rules.extend(
            rules_of(&resolved)
                .filter(|(name, _)| name.starts_with("jsonc/"))
                .map(|(n, v)| (n.clone(), v.clone())),
        );
    }
    Ok(Value::Object(Map::from_iter([(
        "rules".into(),
        rules.into(),
    )])))
}

/// One stylesheet per extension (CSS, SCSS, Less carry different plugin rules).
fn stylelint_config(bin: &Path, world: &World, dir: &Path) -> Result<Value> {
    let files = world.samples("css", 3);
    if files.is_empty() {
        bail!("no CSS, SCSS or Less file was found to resolve the config for");
    }
    let mut merged = Map::new();
    let mut rules = Map::new();
    for file in files {
        let resolved = print_config(bin, dir, file)?;
        rules.extend(rules_of(&resolved).map(|(n, v)| (n.clone(), v.clone())));
        if let Some(sev) = resolved.get("defaultSeverity") {
            merged.insert("defaultSeverity".into(), sev.clone());
        }
    }
    merged.insert("rules".into(), rules.into());
    Ok(Value::Object(merged))
}

/// The options Prettier resolves for one file of a language it formats.
fn prettier_config(world: &World, dir: &Path) -> Result<Value> {
    let file = ["js", "json", "yaml", "css", "markdown", "html"]
        .iter()
        .find_map(|l| world.samples(l, 1).first().copied())
        .ok_or_else(|| anyhow!("no file Prettier formats was found to resolve the config for"))?;
    let mut node = Command::new("node");
    node.args(["-e", PRETTIER_SCRIPT]).arg(file);
    let value = parse(&run(node, dir, "node")?, "prettier")?;
    if value.is_null() {
        bail!("prettier found no config for {}", file.display());
    }
    Ok(value)
}

fn rules_of(config: &Value) -> impl Iterator<Item = (&String, &Value)> {
    config
        .get("rules")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
}

/// `<tool> --print-config <file>`: the config resolved for that file, as JSON.
fn print_config(bin: &Path, dir: &Path, file: &Path) -> Result<Value> {
    let mut command = Command::new(bin);
    command.arg("--print-config").arg(file);
    let name = bin
        .file_stem()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let text = run(command, dir, &name)?;
    parse(&text, &name)
}

fn parse(text: &str, name: &str) -> Result<Value> {
    serde_json::from_str(text.trim()).with_context(|| format!("{name} printed no JSON"))
}

/// The standard output of `command` run in `dir`; stopped after [`TIMEOUT`] (`run_for`: after
/// `limit`).
fn run(command: Command, dir: &Path, name: &str) -> Result<String> {
    run_for(command, dir, name, TIMEOUT)
}

fn run_for(mut command: Command, dir: &Path, name: &str, limit: Duration) -> Result<String> {
    let mut child = command
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("could not start {name}"))?;
    let mut stdout = child.stdout.take().expect("piped");
    let mut stderr = child.stderr.take().expect("piped");
    let out = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stdout.by_ref().take(MAX_OUTPUT).read_to_string(&mut text);
        text
    });
    let err = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.by_ref().take(64 << 10).read_to_string(&mut text);
        text
    });
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            bail!(
                "{name} did not finish within {} s and was stopped",
                limit.as_secs()
            );
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let (text, errors) = (
        out.join().unwrap_or_default(),
        err.join().unwrap_or_default(),
    );
    if !status.success() {
        let reason: String = errors.trim().lines().take(3).collect::<Vec<_>>().join(" ");
        bail!(
            "{name} failed ({status}){}",
            if reason.is_empty() {
                String::new()
            } else {
                format!(": {reason}")
            }
        );
    }
    Ok(text)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn script(body: &str) -> Command {
        let mut c = Command::new("sh");
        c.args(["-c", body]);
        c
    }

    #[test]
    fn a_tool_that_runs_too_long_is_stopped_and_one_that_fails_says_why() {
        let t = tempfile::tempdir().unwrap();
        let err = run_for(
            script("sleep 5"),
            t.path(),
            "eslint",
            Duration::from_millis(200),
        )
        .unwrap_err();
        assert!(err.to_string().contains("did not finish within"), "{err}");
        let err = run(
            script("echo 'Cannot find module x' >&2; exit 2"),
            t.path(),
            "eslint",
        )
        .unwrap_err();
        assert!(
            err.to_string().contains("eslint failed") && err.to_string().contains("Cannot find"),
            "{err}"
        );
        assert_eq!(run(script("echo hi"), t.path(), "x").unwrap(), "hi\n");
        assert!(
            parse("not json", "eslint")
                .unwrap_err()
                .to_string()
                .contains("printed no JSON")
        );
    }
}
