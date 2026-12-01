//! Black (`pyproject.toml` `[tool.black]`). Black's style is the `python/ruff` preset's; the
//! options Black has map to the same Sudsy options as ruff's, checked against the ruff catalog.

use super::{out::Out, ruff};
use anyhow::{Result, bail};
use serde_json::Value;

const PY: &[&str] = &["python"];

pub fn migrate(config: &Value, out: &mut Out) -> Result<()> {
    let Some(root) = config.as_object() else {
        bail!("the config is not an object");
    };
    out.extend("python/ruff");
    for (key, value) in root {
        match (key.as_str(), value) {
            ("line-length", v) if v.is_u64() => out.opt("line-length", PY, "line_width", v.clone()),
            ("skip-string-normalization", Value::Bool(b)) => {
                out.opt_free(PY, "quote_style", if *b { "preserve" } else { "double" });
            }
            ("skip-magic-trailing-comma", Value::Bool(b)) => out.opt(
                "skip-magic-trailing-comma",
                PY,
                "magic_trailing_comma",
                if *b { "ignore" } else { "respect" },
            ),
            ("target-version", Value::Array(list)) => {
                let versions: Vec<&str> = list.iter().filter_map(Value::as_str).collect();
                ruff::target_version(&versions, key, out);
            }
            ("preview" | "unstable" | "enable-unstable-feature", _) => out.skip("preview"),
            ("include" | "exclude" | "extend-exclude" | "force-exclude", _) => out.skip_why(
                key,
                "Black patterns are regular expressions; list globs under `exclude` in sudsy.yaml",
            ),
            (other, _) => out.skip_why(other, "not a Black option Sudsy maps"),
        }
    }
    Ok(())
}
