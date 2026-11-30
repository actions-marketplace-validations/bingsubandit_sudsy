//! The rule names after the marker of another tool's suppression comment (`# noqa: E501`,
//! `// eslint-disable-next-line no-console`), resolved to Sudsy rule ids through the table codegen
//! writes from the parity catalogs (`data/foreign-ids.txt`): one tool name may map to several
//! rules, several tool names to one.
//!
//! concept: suppression-comments
//! what: Suppression comments in each grammar comment syntax, with optional rule lists, and foreign directives.
//! tools: eslint-disable, rubocop:disable, noqa, pragma warning disable
//! reads: grammar:suppress

const TABLE: &str = include_str!("../data/foreign-ids.txt");

/// The Sudsy rules the entry `name` of the catalog `tool` maps to: a bisection of the table's
/// lines, which codegen sorts by (catalog, entry). No index is built: a run reads a few names at
/// most, and building one costs more than all of them.
fn rules_of(tool: &str, name: &str) -> impl Iterator<Item = &'static str> {
    let key = (tool, name);
    let (mut lo, mut hi) = (TABLE.find('\n').map_or(0, |i| i + 1), TABLE.len());
    let mut found = None;
    while lo < hi && found.is_none() {
        let mid = lo + (hi - lo) / 2;
        let start = TABLE[..mid].rfind('\n').map_or(0, |i| i + 1).max(lo);
        let end = TABLE[start..].find('\n').map_or(TABLE.len(), |i| start + i);
        let mut cols = TABLE[start..end].split('\t');
        match (cols.next(), cols.next()) {
            (Some(t), Some(n)) => match (t, n).cmp(&key) {
                std::cmp::Ordering::Less => lo = end + 1,
                std::cmp::Ordering::Greater => hi = start,
                std::cmp::Ordering::Equal => found = cols.next(),
            },
            _ => break,
        }
    }
    found.into_iter().flat_map(|rules| rules.split(','))
}

/// What follows a marker, as a list of rules: `Some(vec![])` for every rule (no names, or the
/// word `all`), `Some(rules)` for the Sudsy rules the names map to, `None` when names were given
/// and none maps to a rule (the comment silences nothing Sudsy reports). `from` is the row's
/// catalogs with the prefix their names carry in a comment. A name is a word; the separators are
/// blanks, commas and the punctuation tools put around a list (`:`, `=`, `[`, `]`, `(`, `)`), and
/// `--` starts a free-text reason.
pub fn resolve(from: &[(String, String)], tail: &str) -> Option<Vec<&'static str>> {
    let words = tail
        .split(|c: char| c.is_whitespace() || ",:=[]()".contains(c))
        .filter(|w| !w.is_empty())
        .take_while(|w| *w != "--");
    let mut named = false;
    let mut rules: Vec<&'static str> = Vec::new();
    for word in words {
        named = true;
        if word.eq_ignore_ascii_case("all") {
            return Some(Vec::new());
        }
        for (tool, prefix) in from {
            let Some(name) = word.strip_prefix(prefix.as_str()) else {
                continue;
            };
            for rule in rules_of(tool, name) {
                if !rules.contains(&rule) {
                    rules.push(rule);
                }
            }
        }
    }
    (!named || !rules.is_empty()).then_some(rules)
}

#[cfg(test)]
mod tests {
    use super::resolve;

    fn from(tool: &str, prefix: &str) -> Vec<(String, String)> {
        vec![(tool.to_string(), prefix.to_string())]
    }

    #[test]
    fn every_line_of_the_table_is_found_by_the_bisection() {
        for line in super::TABLE.lines().skip(1) {
            let mut cols = line.split('\t');
            let (tool, name, rules) = (
                cols.next().unwrap(),
                cols.next().unwrap(),
                cols.next().unwrap(),
            );
            let found: Vec<&str> = super::rules_of(tool, name).collect();
            assert_eq!(found.join(","), rules, "{tool} {name}");
        }
        assert_eq!(super::rules_of("eslint", "no-such-rule").count(), 0);
        assert_eq!(super::rules_of("zzz", "a").count(), 0);
    }

    #[test]
    fn no_names_or_all_means_every_rule() {
        let f = from("eslint", "");
        assert_eq!(resolve(&f, ""), Some(vec![]));
        assert_eq!(resolve(&f, " -- why"), Some(vec![]));
        assert_eq!(resolve(&f, "all"), Some(vec![]));
    }

    #[test]
    fn names_resolve_through_the_catalog_and_unknown_ones_silence_nothing() {
        let f = from("eslint", "");
        assert_eq!(
            resolve(&f, ": no-debugger, no-empty"),
            Some(vec!["no-debugger", "no-empty-block", "no-empty-catch"])
        );
        assert_eq!(resolve(&f, "no-such-rule"), None);
        // a name of the catalog with its prefix
        let ts = from("typescript-eslint", "@typescript-eslint/");
        assert_eq!(
            resolve(&ts, "@typescript-eslint/no-explicit-any -- why"),
            Some(vec!["no-explicit-any"])
        );
        assert_eq!(resolve(&ts, "no-explicit-any"), None);
    }
}
