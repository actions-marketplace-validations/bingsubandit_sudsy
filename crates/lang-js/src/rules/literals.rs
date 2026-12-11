//! Rules about the text of literals: irregular whitespace and number precision.
//!
//! concept: new no-irregular-whitespace, number-precision
//! what: no-irregular-whitespace: Irregular whitespace characters in source.

use super::{Check, code_text, span};
use crate::generated::kind as k;
use core_rules::RuleContext;
use core_syntax::{SyntaxNode, TextRange, TextSize};

fn at(start: TextSize, offset: usize, len: usize) -> TextRange {
    TextRange::at(
        start + TextSize::from(offset as u32),
        TextSize::from(len as u32),
    )
}

fn irregular(ch: char) -> bool {
    matches!(
        ch,
        '\u{b}' | '\u{c}' | '\u{85}' | '\u{a0}' | '\u{1680}' | '\u{180e}' | '\u{2000}'
            ..='\u{200b}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// Whitespace other than space, tab and line breaks, outside strings (a BOM at the start is not
/// part of the text ESLint reads).
pub(super) fn irregular_whitespace(c: &Check, root: &SyntaxNode, ctx: &mut RuleContext<'_>) {
    let text = ctx.file.text;
    if text.bytes().all(|b| b.is_ascii() && b != 0x0b && b != 0x0c) {
        return;
    }
    let strings: Vec<TextRange> = (root.descendants_with_tokens())
        .filter_map(|e| e.into_token())
        .filter(|t| t.kind() == k::STRING)
        .map(|t| t.text_range())
        .collect();
    let mut run: Option<usize> = None;
    for (i, ch) in text
        .char_indices()
        .chain(std::iter::once((text.len(), 'a')))
    {
        match (run, irregular(ch) && !(i == 0 && ch == '\u{feff}')) {
            (None, true) => run = Some(i),
            (Some(start), false) => {
                run = None;
                let range = at(TextSize::from(0), start, i - start);
                if !strings.iter().any(|s| s.contains(range.start())) {
                    c.hit(ctx, range, "");
                }
            }
            _ => {}
        }
    }
}

pub(super) fn loss_of_precision(c: &Check, n: &SyntaxNode, ctx: &mut RuleContext<'_>) {
    if core_rules::number_precision::loses_precision(&code_text(n)) {
        c.hit(ctx, span(ctx, n), "");
    }
}
