//! The fix of an unused import: delete the imported name with its comma, or the whole import
//! statement when it imports nothing else. A language says what an import statement and an
//! imported name are by tags (`#import`: the statement; the names are its children of one kind).
//! No fix when a comment is in the way, when the statement shares its line with other code, or
//! when it is the only statement of its body.
//!
//! concept: unused-import-fix
//! what: Delete an unused imported name or import statement.
//! tools: ruff F401, pyflakes
//! reads: family:scope

use super::cx::Cx;
use crate::Edit;
use core_syntax::{SyntaxNode, TextRange};

/// The edits that remove the import of the name at `at`, when that is safe to write.
pub(super) fn remove_import(cx: &Cx, at: TextRange) -> Option<Vec<Edit>> {
    let g = cx.file.grammar;
    let text = cx.file.text;
    let start = cx.root().covering_element(at);
    let mut name = match start {
        core_syntax::SyntaxElement::Node(n) => n,
        core_syntax::SyntaxElement::Token(t) => t.parent()?,
    };
    while !name.parent().is_some_and(|p| cx.tag(&p, "import")) {
        name = name.parent()?;
    }
    let statement = name.parent()?;
    let names: Vec<SyntaxNode> = statement
        .children()
        .filter(|c| c.kind() == name.kind())
        .collect();
    if names.len() > 1 {
        let i = names.iter().position(|n| *n == name)?;
        return crate::remove_node::from_list(&names, i, g);
    }
    crate::remove_node::statement(&statement, g, text)
}
