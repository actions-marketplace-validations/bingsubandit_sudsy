//! ruff (`.ruff.toml`, `ruff.toml`, `pyproject.toml` `[tool.ruff]`): the formatter settings and
//! the rule selection, mapped through the parity catalog `docs/ai/parity/ruff.yaml`.

use super::out::Out;
use anyhow::{Result, bail};
use languages::catalog;
use serde_json::{Map, Value};
use std::collections::BTreeSet;

pub const FILES: [&str; 2] = [".ruff.toml", "ruff.toml"];
const PY: &[&str] = &["python"];
/// What ruff selects without a `select`; the `python/ruff` preset sets these rules.
const DEFAULT_SELECT: [&str; 4] = ["E4", "E7", "E9", "F"];
/// The lint settings that choose rules.
const SELECTION: [&str; 6] = [
    "select",
    "extend-select",
    "ignore",
    "extend-ignore",
    "per-file-ignores",
    "extend-per-file-ignores",
];
/// Newest first: a `target-version` Sudsy has no syntax level for is listed.
const TARGETS: [&str; 7] = ["3.15", "3.14", "3.13", "3.12", "3.11", "3.10", "3.9"];

pub fn migrate(config: &Value, out: &mut Out) -> Result<()> {
    let Some(root) = config.as_object() else {
        bail!("the config is not an object");
    };
    out.extend("python/ruff");
    // Settings of the lint section that older configs keep at the top level.
    let mut lint = Map::new();
    for (key, value) in root {
        match (key.as_str(), value) {
            ("line-length", v) if v.is_u64() => out.opt("line-length", PY, "line_width", v.clone()),
            ("indent-width", v) if v.is_u64() => {
                out.opt("indent-width", PY, "indent_size", v.clone());
            }
            ("target-version", Value::String(s)) => target_version(&[s.as_str()], key, out),
            ("exclude" | "extend-exclude", Value::Array(globs)) => {
                globs
                    .iter()
                    .filter_map(Value::as_str)
                    .for_each(|g| out.exclude(g));
            }
            ("format", Value::Object(section)) => format(section, out),
            ("lint", Value::Object(section)) => lint.extend(section.clone()),
            (k, _) if SELECTION.contains(&k) => {
                lint.entry(key.clone()).or_insert_with(|| value.clone());
            }
            ("extend", _) => out.skip_why(key, "the shared config is not followed"),
            (other, _) => out.skip_why(other, "not a ruff setting Sudsy maps"),
        }
    }
    rules(&lint, out);
    Ok(())
}

/// The lowest of the `pyNN` versions as `target_version`; `key` names the setting in the report.
pub fn target_version(versions: &[&str], key: &str, out: &mut Out) {
    let minors: Vec<u32> = versions
        .iter()
        .filter_map(|v| v.strip_prefix("py3")?.parse().ok())
        .collect();
    let Some(low) = minors.iter().min() else {
        return out.skip_why(key, "not a pyNN version");
    };
    let version = format!("3.{low}");
    if TARGETS.contains(&version.as_str()) {
        out.opt("target-version", PY, "target_version", version);
    } else {
        out.skip_why(key, "Sudsy checks syntax for Python 3.9 to 3.15");
    }
}

fn format(section: &Map<String, Value>, out: &mut Out) {
    for (key, value) in section {
        match (key.as_str(), value) {
            ("quote-style", Value::String(s))
                if matches!(s.as_str(), "double" | "single" | "preserve") =>
            {
                out.opt("quote-style", PY, "quote_style", s.clone());
            }
            ("indent-style", Value::String(s)) if matches!(s.as_str(), "space" | "tab") => {
                out.opt("indent-style", PY, "indent_style", s.clone());
            }
            ("skip-magic-trailing-comma", Value::Bool(b)) => out.opt(
                "skip-magic-trailing-comma",
                PY,
                "magic_trailing_comma",
                if *b { "ignore" } else { "respect" },
            ),
            ("line-ending", Value::String(s)) => match s.as_str() {
                "auto" | "lf" => out.opt("line-ending", PY, "end_of_line", s.clone()),
                "cr-lf" => out.opt("line-ending", PY, "end_of_line", "crlf"),
                _ => out.skip_why("format.line-ending", "use auto, lf or cr-lf"),
            },
            ("docstring-code-format" | "docstring-code-line-length" | "preview", _) => {
                out.skip(key);
            }
            ("quote-style" | "indent-style" | "skip-magic-trailing-comma", _) => {
                out.skip_why(&format!("format.{key}"), "not a value Sudsy maps");
            }
            (other, _) => out.skip_why(&format!("format.{other}"), "not a ruff setting Sudsy maps"),
        }
    }
}

/// The ruff rule codes of the catalog with the Sudsy rules that report each.
fn codes() -> Vec<(&'static str, Vec<&'static str>)> {
    let code = |id: &str| {
        id.starts_with(|c: char| c.is_ascii_uppercase())
            && id.ends_with(|c: char| c.is_ascii_digit())
            && id.chars().all(|c| c.is_ascii_alphanumeric())
    };
    catalog::entries("ruff")
        .iter()
        .flat_map(|e| e.id.split([',', '/']).map(move |id| (id.trim(), e)))
        .filter(|(id, _)| code(id))
        .map(|(id, e)| (id, e.rules().collect()))
        .collect()
}

/// Whether a selector (`F`, `E4`, `E401`, `ALL`) names `code`.
fn names(selector: &str, code: &str) -> bool {
    selector == "ALL" || code.starts_with(selector)
}

/// ruff's rule: the most specific selector that names the code decides, `ignore` on a tie.
fn on(code: &str, select: &[String], ignore: &[String]) -> bool {
    let best = |list: &[String]| {
        list.iter()
            .filter(|s| names(s, code))
            .map(|s| if s == "ALL" { 0 } else { s.len() })
            .max()
    };
    match (best(select), best(ignore)) {
        (Some(s), Some(i)) => s > i,
        (Some(_), None) => true,
        _ => false,
    }
}

/// The codes of `rule` that the selection turns on; the first is the catalog entry that maps it.
fn enabled(
    codes: &[(&'static str, Vec<&'static str>)],
    rule: &str,
    select: &[String],
    ignore: &[String],
) -> Vec<&'static str> {
    codes
        .iter()
        .filter(|(c, r)| r.contains(&rule) && on(c, select, ignore))
        .map(|(c, _)| *c)
        .collect()
}

fn strings(lint: &Map<String, Value>, keys: &[&str]) -> Vec<String> {
    keys.iter()
        .filter_map(|k| lint.get(*k)?.as_array())
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect()
}

/// `select`, `extend-select`, `ignore` and `per-file-ignores` as rule levels, against what the
/// `python/ruff` preset (ruff's default selection) already sets.
fn rules(lint: &Map<String, Value>, out: &mut Out) {
    for key in lint.keys().filter(|k| !SELECTION.contains(&k.as_str())) {
        out.skip_why(&format!("lint.{key}"), "not a ruff setting Sudsy maps");
    }
    let default: Vec<String> = DEFAULT_SELECT.map(String::from).to_vec();
    let base = if lint.contains_key("select") {
        strings(lint, &["select"])
    } else {
        default.clone()
    };
    let select: Vec<String> = base
        .into_iter()
        .chain(strings(lint, &["extend-select"]))
        .collect();
    let ignore = strings(lint, &["ignore", "extend-ignore"]);
    let codes = codes();
    let mut seen = BTreeSet::new();
    for selector in &select {
        let matched: Vec<_> = codes.iter().filter(|(c, _)| names(selector, c)).collect();
        let key = format!("select {selector}");
        if matched.is_empty() {
            out.skip_why(&key, "not a ruff rule code");
        } else if let n @ 1.. = matched.iter().filter(|(_, r)| r.is_empty()).count()
            && seen.insert(key.clone())
        {
            out.skip_why(
                &key,
                &format!("{n} of {} rules have no Sudsy rule", matched.len()),
            );
        }
    }
    let rule_names: BTreeSet<&str> = codes.iter().flat_map(|(_, r)| r.iter().copied()).collect();
    let enabled =
        |rule: &str, select: &[String], ignore: &[String]| enabled(&codes, rule, select, ignore);
    for rule in &rule_names {
        let (was, now) = (
            enabled(rule, &default, &[]),
            enabled(rule, &select, &ignore),
        );
        match (was.first(), now.first()) {
            (Some(code), None) => out.rule(code, "python", rule, "off"),
            (None, Some(code)) => out.rule(code, "python", rule, "warn"),
            _ => {}
        }
    }
    let per_file = ["per-file-ignores", "extend-per-file-ignores"]
        .iter()
        .filter_map(|k| lint.get(*k)?.as_object())
        .flatten();
    for (glob, list) in per_file {
        let ignored: Vec<String> = list
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        // A bare name matches in every directory.
        let files = if glob.contains('/') {
            glob.clone()
        } else {
            format!("**/{glob}")
        };
        for rule in &rule_names {
            let now = enabled(rule, &select, &ignore);
            // Off only where every code that reports the rule is ignored.
            if let Some(code) = now.first()
                && now.iter().all(|c| ignored.iter().any(|i| names(i, c)))
            {
                out.rule_in(code, &files, "python", rule, "off");
            }
        }
    }
}
