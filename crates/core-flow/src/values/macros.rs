//! `#define` macros of the file, seen through by the value-flow walker: a use of a function-like
//! macro is replaced by its body with the arguments written in (text, as a preprocessor does) and
//! the result is read by the language's own parser, so the walker follows what the macro does to the
//! locals around it (`KCSAN_EXPECT_READ_BARRIER(b, o)` dereferences a pointer the caller left null).
//! Skipped, and kept as the old "a macro may write anything" rule: `##` pasting, variable-argument
//! macros, macros that are only in another file, an expansion the parser rejects.
//!
//! concept: macro-expansion
//! what: Same-file `#define` expansion (object-like and function-like, argument substitution, stringizing, depth cap) for analyses that read code.
//! tools: cppcheck
//! reads: rule:value-flow

use super::Walker;
use super::state::St;
use core_syntax::{Grammar, SyntaxNode};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Nested expansions deeper than this are not followed.
pub(super) const MAX_DEPTH: usize = 4;
/// Expansions followed in one function; more are left as they are.
const MAX_EXPANSIONS: usize = 2000;
/// Substitution passes of object-like macros inside one expansion.
const OBJECT_PASSES: usize = 3;

/// A macro: `params` is `None` for an object-like one.
#[derive(Debug)]
struct Macro {
    params: Option<Vec<String>>,
    body: String,
}

/// The macros of one file, by name (the last definition wins).
#[derive(Debug, Default)]
pub(super) struct Macros(HashMap<String, Macro>);

thread_local! {
    /// The macros of the file last read, so the functions of a file read its directives once.
    static LAST: RefCell<Option<(SyntaxNode, Rc<Macros>)>> = const { RefCell::new(None) };
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Macros {
    /// The macros of the file `root`, found by the directives named `define_words`.
    pub(super) fn of_file(g: &Grammar, root: &SyntaxNode, define_words: &[String]) -> Rc<Macros> {
        let cached = LAST.with(|l| {
            l.borrow()
                .as_ref()
                .filter(|(r, _)| r == root)
                .map(|(_, m)| m.clone())
        });
        if let Some(m) = cached {
            return m;
        }
        let made = Rc::new(Self::collect(g, root, define_words));
        LAST.with(|l| *l.borrow_mut() = Some((root.clone(), made.clone())));
        made
    }

    fn collect(g: &Grammar, root: &SyntaxNode, define_words: &[String]) -> Macros {
        let mut all = HashMap::new();
        for d in root
            .descendants()
            .filter(|n| g.has_tag(n.kind(), "directive"))
        {
            let toks: Vec<_> = d
                .children_with_tokens()
                .filter_map(|e| e.into_token())
                .filter(|t| !g.is_trivia(t.kind()) && !t.text().starts_with('\\'))
                .collect();
            let mut at = usize::from(toks.first().is_some_and(|t| t.text() == "#"));
            if !toks
                .get(at)
                .is_some_and(|t| define_words.iter().any(|w| w == t.text()))
            {
                continue;
            }
            at += 1;
            let Some(name) = toks.get(at) else {
                continue;
            };
            let mut body_from = name.text_range().end();
            let mut params = None;
            if let Some(open) = toks
                .get(at + 1)
                .filter(|t| t.text() == "(" && t.text_range().start() == name.text_range().end())
            {
                let mut names = Vec::new();
                let mut closed = false;
                let mut variadic = false;
                for t in &toks[at + 2..] {
                    body_from = t.text_range().end();
                    match t.text() {
                        ")" => {
                            closed = true;
                            break;
                        }
                        "," => {}
                        "..." => variadic = true,
                        w => names.push(w.to_string()),
                    }
                }
                let _ = open;
                if !closed || variadic {
                    continue;
                }
                params = Some(names);
            }
            let text = d.text().to_string();
            let from = usize::from(body_from - d.text_range().start());
            let body = text
                .get(from..)
                .unwrap_or("")
                .replace("\\\r\n", " ")
                .replace("\\\n", " ")
                .trim()
                .to_string();
            all.insert(name.text().to_string(), Macro { params, body });
        }
        Macros(all)
    }

    /// Is `name` a function-like macro?
    pub(super) fn is_function_like(&self, name: &str) -> bool {
        self.0.get(name).is_some_and(|m| m.params.is_some())
    }

    /// The body of the function-like macro `name` with `args` written in; `None` for a mismatch of
    /// the argument count or a body this cannot expand (`##`).
    pub(super) fn expand(&self, name: &str, args: &[String]) -> Option<String> {
        let m = self.0.get(name)?;
        let params = m.params.as_ref()?;
        let none = params.is_empty() && args.len() == 1 && args[0].trim().is_empty();
        if params.len() != args.len() && !none {
            return None;
        }
        if m.body.contains("##") {
            return None;
        }
        let mut text = substitute(&m.body, |w, stringize| {
            let i = params.iter().position(|p| p == w)?;
            let arg = args.get(i)?.trim();
            Some(if stringize {
                format!("\"{}\"", arg.replace('\\', "\\\\").replace('"', "\\\""))
            } else {
                arg.to_string()
            })
        });
        for _ in 0..OBJECT_PASSES {
            let next = substitute(&text, |w, _| {
                self.0
                    .get(w)
                    .filter(|m| m.params.is_none() && !m.body.is_empty() && m.body != w)
                    .map(|m| m.body.clone())
            });
            if next == text {
                break;
            }
            text = next;
        }
        Some(text)
    }
}

/// `text` with every whole word `f` answers replaced (not inside string or character literals); `f`
/// is told whether the word follows a single `#` (stringizing).
fn substitute(text: &str, f: impl Fn(&str, bool) -> Option<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '\'' {
            let start = i;
            i += 1;
            while i < chars.len() && chars[i] != c {
                i += usize::from(chars[i] == '\\') + 1;
            }
            i = (i + 1).min(chars.len());
            out.extend(&chars[start..i]);
        } else if is_word(c) && !c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && is_word(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let stringize = out.trim_end().ends_with('#') && !out.trim_end().ends_with("##");
            match f(&word, stringize) {
                Some(r) => {
                    if stringize {
                        let kept = out.trim_end().len() - 1;
                        out.truncate(kept);
                    }
                    out.push_str(&r);
                }
                None => out.push_str(&word),
            }
        } else if c.is_ascii_digit() {
            while i < chars.len() && is_word(chars[i]) {
                out.push(chars[i]);
                i += 1;
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// The word `text` starts with and the arguments of the parenthesized list after it (split at the
/// commas outside brackets and literals), when `text` is a call written that way.
fn call_parts(text: &str) -> Option<(String, Vec<String>)> {
    let text = text.trim_start();
    let end = text.find(|c: char| !is_word(c))?;
    let (name, rest) = text.split_at(end);
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let rest = rest.trim_start().strip_prefix('(')?;
    let (mut depth, mut args, mut cur) = (0usize, Vec::new(), String::new());
    let mut it = rest.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' | '\'' => {
                cur.push(c);
                while let Some(d) = it.next() {
                    cur.push(d);
                    if d == '\\' {
                        cur.extend(it.next());
                    } else if d == c {
                        break;
                    }
                }
            }
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(c);
            }
            ')' | ']' | '}' if depth > 0 => {
                depth -= 1;
                cur.push(c);
            }
            ')' => {
                args.push(cur.trim().to_string());
                return Some((name.to_string(), args));
            }
            ',' if depth == 0 => args.push(std::mem::take(&mut cur).trim().to_string()),
            _ => cur.push(c),
        }
    }
    None
}

impl Walker<'_> {
    /// Follows the use of a function-like macro in `n` (a call or a macro statement) when the
    /// file defines it; `false` leaves the use to the caller.
    pub(super) fn expand_use(&mut self, n: &SyntaxNode, st: &mut St) -> bool {
        let Some(parse) = self.parse else {
            return false;
        };
        if self.stack.len() >= MAX_DEPTH
            || self.expansions >= MAX_EXPANSIONS
            || self.spec.define_words.is_empty()
        {
            return false;
        }
        let text = n.text().to_string();
        let Some((name, args)) = call_parts(&text) else {
            return false;
        };
        if self.stack.contains(&name) {
            return false;
        }
        let macros = self.macros();
        if !macros.is_function_like(&name) {
            return false;
        }
        let Some(expanded) = macros.expand(&name, &args) else {
            return false;
        };
        let g = self.g;
        let tree = self
            .fragments
            .entry(expanded.clone())
            .or_insert_with(|| parse(&expanded))
            .clone();
        let Some(block) = tree.and_then(|t| {
            t.descendants()
                .find(|d| g.has_tag(d.kind(), "function"))
                .and_then(|f| g.slot(&f, "body"))
                .and_then(|b| b.into_node())
        }) else {
            return false;
        };
        self.expansions += 1;
        let names = self.names.clone();
        let outer = self.site;
        let at = n
            .descendants_with_tokens()
            .filter_map(|e| e.into_token())
            .find(|t| !g.is_trivia(t.kind()))
            .map_or(n.text_range(), |t| t.text_range());
        self.site.get_or_insert(at);
        self.stack.push(name);
        self.stmt(&block, st);
        self.stack.pop();
        self.site = outer;
        self.names = names;
        true
    }

    /// The macros of the file the function is in.
    fn macros(&mut self) -> Rc<Macros> {
        if let Some(m) = &self.macros {
            return m.clone();
        }
        let root = self.root.clone();
        let m = Macros::of_file(self.g, &root, &self.spec.define_words);
        self.macros = Some(m.clone());
        m
    }
}
