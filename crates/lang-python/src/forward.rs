//! Quoted annotations (`x: "Foo"`, `List["Foo"]`, `cast("Foo", x)`) that are not one Python
//! expression: the string is code, parsed with the Python grammar (the shared scope model reads
//! its names, `core_rules::scope_rules`).
//!
//! concept: scope-rules

use crate::adapter::parse_snippet;
use crate::generated::kind as k;
use crate::semantic::Cx;
use crate::text::parts;
use core_syntax::TextRange;

/// Where the quoted annotations of the file are no expression, and why.
pub fn syntax_errors(cx: &Cx) -> Vec<(TextRange, String)> {
    let mut errors = Vec::new();
    for t in &cx.s.texts {
        let string = t.node(&cx.root);
        let range = cx.range(&string);
        let pieces = parts(&string);
        if pieces.is_empty() || pieces.iter().any(|p| p.bytes || p.inner.contains('\\')) {
            continue;
        }
        // Adjacent strings are one string: `"int" "str"` is `intstr`.
        let inner: String = pieces.iter().map(|p| p.inner.as_str()).collect();
        let parsed = parse_snippet(&inner);
        let body: Vec<_> = parsed.tree.children().collect();
        let fails = !matches!(body.as_slice(), [stmt] if stmt.kind() == k::STMT_EXPR)
            || !parsed.errors.is_empty();
        if fails {
            errors.push((range, inner));
        }
    }
    errors
}
