//! Suppression comments, in each grammar's comment syntax, each with an optional rule list (none:
//! every rule): `sudsy-disable-next-line`, `sudsy-disable-line`, `sudsy-disable` ... `sudsy-enable`
//! (a block) and `sudsy-disable-file`. The marker words come from the grammar's `suppress` lines;
//! a grammar without them (and plain JSON, which has no comments) has config-only suppression.
//! A row that ends in `from <catalog>` names the markers of another tool (`# noqa`,
//! `// eslint-disable-next-line`): the names after it are that tool's, resolved to Sudsy rules
//! through the parity catalogs ([`crate::suppress_ids`]); a marker is matched as a whole word,
//! the longest one first, so `eslint-disable` does not take `eslint-disable-next-line`.
//!
//! concept: suppression-comments
//! what: Suppression comments in each grammar comment syntax, with optional rule lists, and foreign directives.
//! tools: eslint-disable, rubocop:disable, noqa, pragma warning disable
//! reads: grammar:suppress

use crate::diagnostic::Diagnostic;
use crate::rule::FileContext;
use crate::suppress_ids::resolve;
use core_syntax::{Grammar, Suppression, TextRange, TextSize};

/// The role name in `suppress disable-next-line "..."`.
const ROLE: &str = "disable-next-line";

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// `disable-next-line`: silences the line after the comment.
    NextLine,
    /// `disable-line`: silences the line the comment ends on.
    Line,
    /// `disable`: from the comment's line on, until an `enable` naming the rule.
    Disable,
    Enable,
    /// `disable-file`: the whole file.
    File,
    /// The language's own syntax silences the rule inside the range.
    Span(TextRange),
}

/// What a role does.
#[derive(Clone, Copy)]
enum Act {
    Plain(Kind),
    /// On a line of its own the comment acts as the first kind, after code on its line as the
    /// second.
    OwnLine(Kind, Kind),
    /// The words after the marker are no rule names (`CHECKSTYLE:OFF`): every rule.
    Every(Kind),
}

/// What a directive role does; `None` for the roles that are not directives (`ignore*`, ...).
fn act_of(role: &str) -> Option<Act> {
    Some(match role {
        ROLE => Act::Plain(Kind::NextLine),
        "disable-line" => Act::Plain(Kind::Line),
        "disable" => Act::Plain(Kind::Disable),
        "enable" => Act::Plain(Kind::Enable),
        "disable-file" => Act::Plain(Kind::File),
        "disable-line-or-next" => Act::OwnLine(Kind::NextLine, Kind::Line),
        "disable-line-or-block" => Act::OwnLine(Kind::Disable, Kind::Line),
        "disable-all" => Act::Every(Kind::Disable),
        "enable-all" => Act::Every(Kind::Enable),
        _ => return None,
    })
}

/// The most stems (shared starts of markers) a grammar's directive markers are searched by.
const STEMS: usize = 8;

/// The words to search a file's text for before looking at its comments: the markers of the
/// directive roles, those that start alike (`eslint-disable-line`, `eslint-enable`) as their
/// common start when it is at least six bytes long or the shorter one whole. A grammar has to
/// fit [`STEMS`] (a test over the checked-in grammars).
fn stems(g: &Grammar) -> ([&str; STEMS], usize) {
    let mut out = [""; STEMS];
    let mut n = 0;
    for s in &g.suppressions {
        if act_of(&s.role).is_none() {
            continue;
        }
        let marker = s.marker.as_str();
        let shared = |stem: &str| {
            let len = stem
                .bytes()
                .zip(marker.bytes())
                .take_while(|(x, y)| x == y)
                .count();
            let len = (0..=len)
                .rev()
                .find(|&l| stem.is_char_boundary(l))
                .unwrap_or(0);
            (len >= 6 || len == stem.len().min(marker.len())).then_some(len)
        };
        match out[..n].iter().position(|stem| shared(stem).is_some()) {
            Some(i) => out[i] = &out[i][..shared(out[i]).unwrap_or(0)],
            None if n < STEMS => {
                out[n] = marker;
                n += 1;
            }
            None => {}
        }
    }
    (out, n)
}

struct Directive {
    kind: Kind,
    /// Zero-based line the comment ends on.
    line: usize,
    /// Sudsy's own markers: the rules named; empty (with no `named`): every rule.
    rules: Vec<String>,
    /// Another tool's markers: the Sudsy rules its names map to; empty (with no `rules`): every rule.
    named: Vec<&'static str>,
}

impl Directive {
    fn names(&self, rule: &str) -> bool {
        (self.rules.is_empty() && self.named.is_empty())
            || self.rules.iter().any(|r| r == rule)
            || self.named.contains(&rule)
    }
}

pub struct Suppressions(Vec<Directive>);

impl Suppressions {
    pub fn scan(file: &FileContext<'_>) -> Suppressions {
        let mut out = Self::comments(file);
        out.extend(
            file.hooks
                .suppressed_ranges(file)
                .into_iter()
                .map(|(rule, range)| Directive {
                    kind: Kind::Span(range),
                    line: 0,
                    rules: vec![rule],
                    named: Vec::new(),
                }),
        );
        Suppressions(out)
    }

    fn comments(file: &FileContext<'_>) -> Vec<Directive> {
        let g = file.grammar;
        // Most files have no directive: a text search for the markers' stems is much cheaper
        // than walking the tree, and the comments that hold a stem are looked up by position.
        let (stems, n) = stems(g);
        let mut at: Vec<usize> = Vec::new();
        for stem in &stems[..n] {
            at.extend(memchr::memmem::find_iter(
                file.text.as_bytes(),
                stem.as_bytes(),
            ));
        }
        if at.is_empty() {
            return Vec::new();
        }
        at.sort_unstable();
        let mut out = Vec::new();
        let mut done_to = 0;
        for i in at {
            let Some(token) = u32::try_from(i)
                .ok()
                .and_then(|i| file.root.token_at_offset(i.into()).right_biased())
            else {
                continue;
            };
            let start = usize::from(token.text_range().start());
            // a comment is looked at once, however many stems it holds
            if start < done_to || !g.has_tag(token.kind(), "comment") {
                continue;
            }
            done_to = usize::from(token.text_range().end());
            let body = g.comment_body(token.text());
            let Some((row, act, rest)) = Self::marker(g, body) else {
                continue;
            };
            let alone = || {
                let before = &file.text[..start];
                before[before.rfind('\n').map_or(0, |i| i + 1)..]
                    .trim()
                    .is_empty()
            };
            let kind = match act {
                Act::Plain(k) | Act::Every(k) => k,
                Act::OwnLine(own_line, trailing) => {
                    if alone() {
                        own_line
                    } else {
                        trailing
                    }
                }
            };
            let (rules, named) = match (act, row.from.is_empty()) {
                (Act::Every(_), _) => (Vec::new(), Vec::new()),
                (_, true) => (
                    rest.split(|c: char| c == ',' || c.is_whitespace())
                        .filter(|r| !r.is_empty())
                        .map(str::to_string)
                        .collect(),
                    Vec::new(),
                ),
                (_, false) => match resolve(&row.from, rest) {
                    Some(named) => (Vec::new(), named),
                    None => continue,
                },
            };
            let end = token.text_range().end();
            // A comment that ends with its line break ends on the next line's start.
            let ends_line = token.text().ends_with(['\n', '\r']);
            let line = file.lines.line(end) - usize::from(ends_line);
            out.push(Directive {
                kind,
                line,
                rules,
                named,
            });
        }
        out
    }

    /// The row whose marker starts the comment, or a part of it that another tool's comment
    /// separates by the line comment's prefix (`# pylint: disable=x  # noqa`), as a whole word:
    /// the longest marker wins. The text after the marker comes with it.
    fn marker<'a>(g: &'a Grammar, body: &'a str) -> Option<(&'a Suppression, Act, &'a str)> {
        let mut best: Option<(&Suppression, Act, &str)> = None;
        let mut try_part = |first: bool, part: &'a str| {
            let part = part.trim().trim_start_matches('*').trim_start();
            for row in &g.suppressions {
                let Some(act) = act_of(&row.role) else {
                    continue;
                };
                // Only another tool's marker may follow other text in the comment.
                if !first && row.from.is_empty() {
                    continue;
                }
                let Some(rest) = part.strip_prefix(row.marker.as_str()) else {
                    continue;
                };
                let word_ends = match rest.chars().next() {
                    None => true,
                    Some(c) if row.from.is_empty() => c.is_whitespace(),
                    Some(c) => !(c.is_alphanumeric() || c == '-' || c == '_'),
                };
                if word_ends && best.is_none_or(|b| b.0.marker.len() < row.marker.len()) {
                    best = Some((row, act, rest));
                }
            }
        };
        match g.comments.line.as_deref().filter(|p| !p.is_empty()) {
            Some(prefix) => {
                for (i, part) in body.split(prefix).enumerate() {
                    try_part(i == 0, part);
                }
            }
            None => try_part(true, body),
        }
        best
    }

    pub fn suppresses(&self, file: &FileContext<'_>, d: &Diagnostic) -> bool {
        self.suppresses_at(file, &d.rule, d.range.start())
    }

    /// Does a directive silence `rule` on the line `at` is on?
    pub fn suppresses_at(&self, file: &FileContext<'_>, rule: &str, at: TextSize) -> bool {
        let line = file.lines.line(at);
        let mut blocked = false;
        for s in self.0.iter().filter(|s| s.names(rule)) {
            match s.kind {
                Kind::NextLine if s.line + 1 == line => return true,
                Kind::Line if s.line == line => return true,
                Kind::File => return true,
                Kind::Span(r) if r.contains(at) => return true,
                // Directives are in document order: the last one at or above the line wins.
                Kind::Disable if s.line <= line => blocked = true,
                Kind::Enable if s.line <= line => blocked = false,
                _ => {}
            }
        }
        blocked
    }
}

/// The comment that suppresses `rule` on the next line, in the grammar's comment syntax; `None`
/// when the grammar has no marker or no comments.
pub fn directive_comment(grammar: &Grammar, rule: &str) -> Option<String> {
    let marker = &grammar
        .suppressions
        .iter()
        .find(|s| s.role == ROLE && s.from.is_empty())?
        .marker;
    if let Some(prefix) = &grammar.comments.line {
        return Some(format!("{prefix} {marker} {rule}"));
    }
    let (open, close) = grammar.comments.block.as_ref()?;
    Some(format!("{open} {marker} {rule} {close}"))
}

crate::rule! {
    pub UnknownRuleInDirective {
        id: "unknown-rule-in-directive",
        category: Suspicious,
        default: Off,
        description: "Reports a comment that disables rules of another tool (`# rubocop:disable \
              Foo/Bar`) by a `Group/Name` whose group the tool does not have, for example the \
              group of an extension that is not installed. A name inside a known group is not \
              checked (the groups are listed in the grammar's `suppress directive-group` rows).",
        why: "A directive with a group the tool does not have does not suppress what the author \
              expects, so the finding stays or the directive is ignored. It is usually a typo in \
              the group name or an extension that is missing in the project.\n\
              To fix, correct the name, or install the extension.",
        example: "# rubocop:disable Rails/Foo   // Rails is not a department of RuboCop itself",
    }

    fn check_file(&self, file: &FileContext<'_>, ctx: &mut crate::rule::RuleContext<'_>) {
        let g = file.grammar;
        let rows = |role: &'static str| g.suppressions.iter().filter(move |s| s.role == role);
        let groups: Vec<&str> = rows("directive-group").map(|s| s.marker.as_str()).collect();
        for marker in rows("directive").map(|s| s.marker.as_str()) {
            if !file.text.contains(marker) {
                continue;
            }
            for token in file
                .root
                .descendants_with_tokens()
                .filter_map(|e| e.into_token())
                .filter(|t| g.has_tag(t.kind(), "comment") && t.text().contains(marker))
            {
                let text = token.text();
                let rest = &text[text.find(marker).unwrap_or(0) + marker.len()..];
                let line = rest.lines().next().unwrap_or("");
                // the word after the marker is the action (`disable`), then come the names
                let names = line.split_once(char::is_whitespace).map_or("", |(_, r)| r);
                let names = names.split_once("--").map_or(names, |(n, _)| n);
                let unknown = names
                    .split(|c: char| c == ',' || c.is_whitespace())
                    .filter_map(|n| n.split_once('/'))
                    .find(|(group, _)| !groups.contains(group));
                if let Some((group, name)) = unknown {
                    ctx.report(
                        token.text_range(),
                        format!("unknown rule `{group}/{name}` in a directive"),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every checked-in grammar's directive markers fit the stems array, so none is left unsearched.
    #[test]
    fn every_grammar_fits_the_stems() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../grammars");
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "grammar") {
                continue;
            }
            let g = Grammar::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let rows = g
                .suppressions
                .iter()
                .filter(|s| act_of(&s.role).is_some())
                .count();
            let (stems, n) = stems(&g);
            assert!(n < STEMS || rows <= STEMS, "{}: {n} stems", path.display());
            // every marker starts with one of the stems
            for s in g.suppressions.iter().filter(|s| act_of(&s.role).is_some()) {
                assert!(
                    stems[..n].iter().any(|t| s.marker.starts_with(t)),
                    "{}: `{}` is not searched",
                    path.display(),
                    s.marker
                );
            }
        }
    }
}
