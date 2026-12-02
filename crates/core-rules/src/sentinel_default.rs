//! The fix of a default that is built once, when the function is defined (a mutable value, a call):
//! the default becomes a sentinel and a guard that builds the value is inserted at the start of the
//! body, after a docstring. The guard is a text template of the language (params `fix-sentinel` and
//! `fix-guard` of a rule; `{name}`, `{value}`, `{indent}` of the body, `{inner}` one level deeper).
//! No fix when the body starts on the line of the header, the default spans lines, or the body
//! has no statement after a docstring that ends the file.
//!
//! concept: sentinel-default-fix
//! what: Replace a default by a sentinel and build the value at the start of the body.
//! tools: ruff B006, B008, flake8-bugbear
//! reads: tag:statement

use crate::tree::significant_range;
use crate::{Edit, Params, RuleMeta};
use core_syntax::{Grammar, SyntaxNode, TextRange, TextSize};

pub struct SentinelFix {
    sentinel: String,
    guard: String,
    pub title: String,
}

impl SentinelFix {
    /// Reads `fix-sentinel`, `fix-guard` (both or none) and `fix-title`.
    pub fn read_for(p: &mut Params, meta: &RuleMeta) -> Result<Option<SentinelFix>, String> {
        let (sentinel, guard) = (p.optional("fix-sentinel"), p.optional("fix-guard"));
        let title = p.optional("fix-title");
        let (sentinel, guard) = match (sentinel, guard) {
            (None, None) => return Ok(None),
            (Some(s), Some(g)) => (s, g),
            _ => return Err("`fix-sentinel` and `fix-guard` go together".into()),
        };
        if meta.fix.is_none() {
            return Err("`fix-sentinel` needs a `fix-kind`".into());
        }
        Ok(Some(SentinelFix {
            sentinel,
            guard,
            title: title.unwrap_or_else(|| "Build the default in the body".into()),
        }))
    }

    /// The edits for the parameter `name` of `function` whose default is `default`.
    pub fn edits(
        &self,
        function: &SyntaxNode,
        name: &str,
        default: &SyntaxNode,
        g: &Grammar,
        text: &str,
    ) -> Option<Vec<Edit>> {
        let range = significant_range(default, g);
        let value = &text[range];
        if value.contains('\n') {
            return None;
        }
        let (at, indent, unit) = insertion(function, g, text)?;
        let guard = self
            .guard
            .replace("{name}", name)
            .replace("{value}", value)
            .replace("{indent}", &indent)
            .replace("{inner}", &format!("{indent}{unit}"));
        Some(vec![
            Edit::replace(range, self.sentinel.clone()),
            Edit::insert(at, format!("{indent}{guard}\n")),
        ])
    }
}

/// Where the guard goes (the start of a line), the indent of the body and one more level.
fn insertion(function: &SyntaxNode, g: &Grammar, text: &str) -> Option<(TextSize, String, String)> {
    let body: Vec<SyntaxNode> = match function.children().find(|c| g.has_tag(c.kind(), "block")) {
        Some(block) => block.children().collect(),
        None => function.children().collect(),
    };
    let mut statements = body.iter().filter(|c| g.has_tag(c.kind(), "statement"));
    let first = statements.next()?;
    let doc = is_docstring(first, g, text);
    let target = if doc { statements.next() } else { Some(first) };
    let first_range = significant_range(first, g);
    let line_of = |at: TextSize| {
        let at = usize::from(at);
        let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
        (start, text[start..at].to_string())
    };
    let (_, indent) = line_of(first_range.start());
    if !indent.chars().all(|c| c == ' ' || c == '\t') || indent.is_empty() {
        return None; // the body starts on the header's line
    }
    let (head, head_indent) = line_of(significant_range(function, g).start());
    let _ = head;
    let unit = indent.strip_prefix(&head_indent)?.to_string();
    let at = match target {
        Some(t) => line_of(significant_range(t, g).start()).0,
        None => {
            // A docstring is the whole body: the guard follows its line.
            let end = usize::from(first_range.end());
            end + text[end..].find('\n')? + 1
        }
    };
    Some((TextSize::from(at as u32), indent, unit))
}

/// An expression statement that is only a string literal.
fn is_docstring(statement: &SyntaxNode, g: &Grammar, text: &str) -> bool {
    g.has_tag(statement.kind(), "expression-statement") && {
        let range: TextRange = significant_range(statement, g);
        let t = text[range].trim_start_matches(['r', 'R', 'u', 'U', 'b', 'B']);
        t.starts_with("\"\"\"") || t.starts_with("'''") || t.starts_with(['"', '\''])
    }
}
