//! A fix written as data: a regex over the text of a report and a template for what replaces it
//! (`fix-regex`, `fix`, `fix-on`, `fix-title` params of a `check` family rule). The regex runs on
//! the reported text only when a finding is made; a text it does not match gets no fix.
//!
//! concept: none (helper: regex fix of a reported range)

use crate::diagnostic::Edit;
use crate::{Params, Re};
use core_syntax::{TextRange, TextSize};
use std::sync::OnceLock;

pub struct TextFix {
    regex: String,
    template: String,
    on: Option<String>,
    pub title: String,
    /// Built on the first fix: the regex and its group names.
    built: OnceLock<Option<(Re, Vec<String>)>>,
}

impl TextFix {
    /// Reads the params `fix-regex` and `fix` (both or none), `fix-on` (a group name) and
    /// `fix-title`.
    pub fn read(p: &mut Params) -> Result<Option<TextFix>, String> {
        let (re, template) = (p.optional("fix-regex"), p.optional("fix"));
        let (on, title) = (p.optional("fix-on"), p.optional("fix-title"));
        let (re, template) = match (re, template) {
            (None, None) if on.is_none() && title.is_none() => return Ok(None),
            (Some(re), Some(template)) => (re, template),
            _ => return Err("`fix-regex` and `fix` go together".into()),
        };
        Self::new(&re, template, on, title).map(Some)
    }

    /// A fix that costs nothing until a finding asks for it: the regex is built on the first edit.
    /// A debug build (tests, the gate) checks the regex and the group names now; a release build
    /// does not parse a regex that most runs never use.
    pub fn new(
        regex: &str,
        template: String,
        on: Option<String>,
        title: Option<String>,
    ) -> Result<TextFix, String> {
        let on = on.map(|n| n.trim().trim_start_matches('$').to_string());
        if cfg!(debug_assertions) {
            Re::lazy(regex)?;
            let declared = group_names(regex);
            for name in template_names(&template).chain(on.as_deref()) {
                if !declared.iter().any(|g| g == name) {
                    return Err(format!("fix: `{name}` is not a group of `fix-regex`"));
                }
            }
        }
        Ok(TextFix {
            regex: regex.into(),
            template,
            on,
            title: title.unwrap_or_else(|| "Fix".into()),
            built: OnceLock::new(),
        })
    }

    /// The edit for the report at `range` whose text is `text`.
    pub fn edits(&self, text: &str, range: TextRange) -> Option<Vec<Edit>> {
        let (re, groups) = self
            .built
            .get_or_init(|| {
                Re::lazy(&self.regex).ok().map(|re| {
                    let g = re.groups();
                    (re, g)
                })
            })
            .as_ref()?;
        let spans = re.groups_in(text, false)?;
        let group = |name: &str| {
            let i = groups.iter().position(|g| g == name)?;
            spans.get(i).copied().flatten()
        };
        let mut out = String::new();
        let mut rest = self.template.as_str();
        while let Some(at) = rest.find('$') {
            out.push_str(&rest[..at]);
            rest = &rest[at + 1..];
            let (name, len) = name_at(rest);
            if name.is_empty() {
                out.push('$');
                continue;
            }
            let (a, b) = group(name)?;
            out.push_str(&text[a..b]);
            rest = &rest[len..];
        }
        out.push_str(rest);
        let target = match &self.on {
            Some(name) => {
                let (a, b) = group(name)?;
                TextRange::new(
                    range.start() + TextSize::from(a as u32),
                    range.start() + TextSize::from(b as u32),
                )
            }
            None => range,
        };
        Some(vec![Edit::replace(target, out)])
    }
}

/// The names of the named groups of a regex source, in the order they open.
fn group_names(source: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = source;
    while let Some(at) = rest.find("(?") {
        rest = &rest[at + 2..];
        let inner = rest.strip_prefix('P').unwrap_or(rest);
        if let Some(inner) = inner.strip_prefix('<')
            && let Some(end) = inner.find('>')
            && !inner.starts_with(['=', '!'])
        {
            out.push(inner[..end].to_string());
        }
    }
    out
}

/// The group name at the start of `s` (`NAME` or `{NAME}`) and the bytes it takes.
fn name_at(s: &str) -> (&str, usize) {
    if let Some(inner) = s.strip_prefix('{') {
        return match inner.find('}') {
            Some(end) => (&inner[..end], end + 2),
            None => ("", 0),
        };
    }
    let end = s
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(s.len());
    (&s[..end], end)
}

fn template_names(t: &str) -> impl Iterator<Item = &str> {
    t.split('$').skip(1).filter_map(|rest| {
        let (name, _) = name_at(rest);
        (!name.is_empty()).then_some(name)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn fix(pairs: &[(&str, &str)]) -> Result<Option<TextFix>, String> {
        let map: BTreeMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        TextFix::read(&mut Params::new(map))
    }

    fn apply(f: &TextFix, text: &str) -> Option<String> {
        let range = TextRange::new(TextSize::from(0), TextSize::of(text));
        let edit = f.edits(text, range)?.remove(0);
        let (a, b) = (
            usize::from(edit.range.start()),
            usize::from(edit.range.end()),
        );
        Some(format!("{}{}{}", &text[..a], edit.text, &text[b..]))
    }

    #[test]
    fn replaces_the_text_or_a_group() {
        let f = fix(&[
            ("fix-regex", r"^(?<A>[rb]*)f(?<R>[^{}]*)$"),
            ("fix", "$A$R"),
        ])
        .unwrap()
        .unwrap();
        assert_eq!(apply(&f, "rf'x'").as_deref(), Some("r'x'"));
        assert_eq!(apply(&f, "f'{x}'"), None);
        let f = fix(&[
            ("fix-regex", r"^(?<K>a)b$"),
            ("fix", "[$K]"),
            ("fix-on", "K"),
        ])
        .unwrap()
        .unwrap();
        assert_eq!(apply(&f, "ab").as_deref(), Some("[a]b"));
    }

    #[test]
    fn rejects_an_unknown_group_and_a_lone_param() {
        assert!(fix(&[("fix-regex", "a"), ("fix", "$X")]).is_err());
        assert!(fix(&[("fix", "a")]).is_err());
        assert!(fix(&[]).unwrap().is_none());
    }
}
