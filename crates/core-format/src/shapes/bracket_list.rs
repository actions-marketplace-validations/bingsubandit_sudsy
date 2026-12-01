//! Lists of items between two delimiters whose layout is measured, not remembered: the items go on
//! one line when they fit within a width of their own (`cap`), else the last item that runs over
//! the lines hugs the opening delimiter, else one item per line (`vertical` always) or as many on
//! a line as fit (`mixed`). A separator after the last item appears when the list breaks; a list of
//! one item can keep it (`(a,)`), and an item that starts with a `last_texts` token (`..`) is the
//! last and takes none.
//!
//! concept: delimited-list
//! what: Lists with a width of their own for the items on one line, a hugged last item and a fill or vertical break.
//! tools: rustfmt lists, call arguments and struct literals
//! reads: option:line_width

use crate::FormatCtx;
use crate::comments;
use crate::doc::{self, Doc};
use crate::error::FormatError;
use crate::seq::{first, last};
use core_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

type R = Result<Doc, FormatError>;

/// How a language prints the parts of a list.
pub struct Print<'a> {
    pub el: &'a dyn Fn(&SyntaxElement) -> R,
    pub tok: &'a dyn Fn(&SyntaxToken) -> Doc,
    /// Several elements one after the other with the language's spacing.
    pub seq: &'a dyn Fn(&[SyntaxElement]) -> R,
}

/// How a list lays out.
#[derive(Clone, Copy, Default)]
pub struct BracketStyle {
    /// A blank inside the delimiters on one line: `{ a }`.
    pub pad: bool,
    /// The items on one line are at most this many columns wide (0: no limit).
    pub cap: usize,
    /// Always one item per line.
    pub vertical: bool,
    /// No separator after the last item when the list breaks.
    pub no_trailing: bool,
    /// A list of one item keeps its separator (`(a,)`).
    pub single: bool,
    /// As many items on a line as fit when the list breaks.
    pub mixed: bool,
    /// An item that starts with a token of one of these texts takes no separator when last.
    pub last_texts: &'static [&'static str],
}

/// An item of a list: its elements and the separator after it.
pub struct Item {
    pub els: Vec<SyntaxElement>,
    pub comma: Option<SyntaxToken>,
}

/// The items between the delimiters `els[0]` and `els[last]`, split at the `,` tokens.
pub fn items(els: &[SyntaxElement]) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::new();
    let mut cur: Vec<SyntaxElement> = Vec::new();
    for e in &els[1..els.len() - 1] {
        match e {
            SyntaxElement::Token(t) if t.text() == "," => {
                out.push(Item {
                    els: std::mem::take(&mut cur),
                    comma: Some(t.clone()),
                });
            }
            _ => cur.push(e.clone()),
        }
    }
    if !cur.is_empty() {
        out.push(Item {
            els: cur,
            comma: None,
        });
    }
    out
}

fn item_doc(p: &Print<'_>, i: &Item) -> R {
    match i.els.as_slice() {
        [one] => (p.el)(one),
        many => (p.seq)(many),
    }
}

/// Does a line comment follow an item or its separator?
fn comment_breaks(cx: &FormatCtx<'_>, items: &[Item]) -> bool {
    items.iter().any(|i| {
        i.comma
            .as_ref()
            .is_some_and(|c| super::ends_in_line_comment(cx, c))
            || i.els
                .last()
                .and_then(|e| last(cx, e))
                .is_some_and(|t| super::ends_in_line_comment(cx, &t))
    })
}

/// The items one after the other, a separator and `sep` after each.
fn body(
    cx: &FormatCtx<'_>,
    p: &Print<'_>,
    items: &[Item],
    docs: &[Doc],
    style: &BracketStyle,
    sep: Doc,
) -> Doc {
    let mut cells: Vec<Doc> = Vec::new();
    for (n, (i, d)) in items.iter().zip(docs).enumerate() {
        let mut cell = vec![d.clone()];
        let more = n + 1 < items.len();
        let ends = i.els.first().is_some_and(
            |e| matches!(e, SyntaxElement::Token(t) if style.last_texts.contains(&t.text())),
        );
        let one = style.single && items.len() == 1;
        if !more && (ends || one) {
            if one {
                cell.push(doc::lit(","));
            }
            cells.push(doc::concat(cell));
            continue;
        }
        match (&i.comma, more) {
            (Some(c), _) if more || !style.no_trailing => {
                if more {
                    cell.push((p.tok)(c));
                } else {
                    cell.push(doc::if_break((p.tok)(c), doc::nil()));
                }
            }
            (None, false) if !style.no_trailing => {
                cell.push(doc::if_break(doc::lit(","), doc::nil()));
            }
            _ => {}
        }
        cells.push(doc::concat(cell));
    }
    if style.mixed {
        let mut parts = Vec::new();
        for (n, c) in cells.into_iter().enumerate() {
            if n > 0 {
                parts.push(sep.clone());
            }
            parts.push(c);
        }
        return doc::fill(parts);
    }
    let mut parts = Vec::new();
    for (n, (i, c)) in items.iter().zip(cells).enumerate() {
        if n > 0 {
            parts.push(sep.clone());
            if style.vertical
                && i.els
                    .first()
                    .and_then(|e| first(cx, e))
                    .is_some_and(|t| comments::blank_lines_before(cx.grammar, &t) > 0)
            {
                parts.push(doc::hardline());
            }
        }
        parts.push(c);
    }
    doc::concat(parts)
}

/// `els` start with the opening delimiter and end with the closing one.
pub fn bracket_list(
    cx: &FormatCtx<'_>,
    p: &Print<'_>,
    els: &[SyntaxElement],
    style: &BracketStyle,
) -> R {
    bracket_list_hugging(cx, p, els, style, None)
}

/// [`bracket_list`] where `overflow` replaces the document of the last item in the layout that
/// keeps the other items on the line of the opening delimiter (the last argument that overflows).
pub fn bracket_list_hugging(
    cx: &FormatCtx<'_>,
    p: &Print<'_>,
    els: &[SyntaxElement],
    style: &BracketStyle,
    overflow: Option<Doc>,
) -> R {
    let (Some(open), Some(close)) = (els.first(), els.last()) else {
        return (p.seq)(els);
    };
    let its = items(els);
    if its.is_empty() {
        return Ok(doc::concat(vec![(p.el)(open)?, (p.el)(close)?]));
    }
    let docs: Vec<Doc> = its
        .iter()
        .map(|i| item_doc(p, i))
        .collect::<Result<_, _>>()?;
    let soft = if style.pad {
        doc::line()
    } else {
        doc::softline()
    };
    let inner = body(cx, p, &its, &docs, style, doc::line());
    // (a single item has the rest of the line: rustfmt's one-argument rule)
    let inner = if style.cap > 0 && !(its.len() == 1 && !style.pad) {
        doc::cap(style.cap, inner)
    } else {
        inner
    };
    let (open_d, close_d) = ((p.el)(open)?, (p.el)(close)?);
    let mut parts = vec![
        open_d.clone(),
        doc::indent(doc::concat(vec![soft.clone(), inner])),
        soft,
        close_d.clone(),
    ];
    if style.vertical || comment_breaks(cx, &its) {
        parts.push(doc::break_parent());
    }
    let expanded = doc::group(doc::concat(parts));
    let Some(last_doc) = overflow else {
        return Ok(expanded);
    };
    let n = its.len();
    let mut hug = vec![open_d];
    for (i, d) in docs[..n - 1].iter().enumerate() {
        hug.push(d.clone());
        hug.push(match &its[i].comma {
            Some(c) => (p.tok)(c),
            None => doc::lit(","),
        });
        hug.push(doc::lit(" "));
    }
    let mut flat = hug.clone();
    flat.push(docs[n - 1].clone());
    flat.push(close_d.clone());
    hug.push(doc::group_broken(last_doc));
    hug.push(close_d);
    Ok(doc::conditional_group(vec![
        doc::concat(flat),
        doc::concat(hug),
        expanded,
    ]))
}

/// The kinds of last item that may stay on the opening delimiter's line while their own lines
/// break (the data of [`overflow`]).
pub struct HugKinds<'a> {
    /// Kinds that hug as the last of any number of items.
    pub last: &'a [SyntaxKind],
    /// Kinds that hug only as the one item of the list.
    pub sole: &'a [SyntaxKind],
    /// The kind of an arrow (a closure) whose expanded form comes from `arrow`.
    pub arrow: Option<SyntaxKind>,
}

/// The document of the last item in its hugging layout, or `None` when it does not hug: a node of
/// `kinds.arrow` printed by `arrow`, one of `kinds.last`, or the only item of a kind in
/// `kinds.sole`, as the language prints it.
pub fn overflow(
    cx: &FormatCtx<'_>,
    its: &[Item],
    kinds: &HugKinds<'_>,
    arrow: &dyn Fn(&SyntaxNode) -> R,
) -> Result<Option<Doc>, FormatError> {
    let Some(item) = its.last().filter(|i| i.els.len() == 1) else {
        return Ok(None);
    };
    let Some(SyntaxElement::Node(n)) = item.els.first() else {
        return Ok(None);
    };
    let kind = n.kind();
    if kinds.arrow == Some(kind) {
        return arrow(n).map(Some);
    }
    if kinds.last.contains(&kind) || (its.len() == 1 && kinds.sole.contains(&kind)) {
        return cx.format(n).map(Some);
    }
    Ok(None)
}
