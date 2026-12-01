//! The default level of a rule per language (`lint-defaults` of `lang.yaml`) and the messages of
//! the shared rules those defaults rest on.

use provider_api::testing::lint;
use std::path::Path;

fn findings(path: &str, text: &str, rules: &str, rule: &str) -> Vec<String> {
    let providers = languages::providers();
    let provider = providers
        .iter()
        .find(|p| p.file_matchers().iter().any(|m| m.matches(Path::new(path))))
        .expect("a provider handles the file");
    lint(provider.as_ref(), path, text, rules)
        .iter()
        .filter(|d| d.rule == rule)
        .map(|d| d.message.clone())
        .collect()
}

#[test]
fn a_language_sets_the_default_of_a_shared_rule() {
    let swallowed = "try { f(); } catch (e) {}\n";
    // `no-empty-catch` is on in the rule's own default; JavaScript turns it off.
    assert!(findings("a.js", swallowed, "", "no-empty-catch").is_empty());
    assert_eq!(
        findings("a.js", swallowed, "no-empty-catch: warn", "no-empty-catch").len(),
        1
    );
    // Python turns `no-broad-catch` off too.
    let py = "try:\n    f()\nexcept:\n    pass\n";
    assert!(findings("a.py", py, "", "no-broad-catch").is_empty());
    assert_eq!(
        findings(
            "a.py",
            py,
            "no-broad-catch: { level: warn, options: { bare: true } }",
            "no-broad-catch"
        )
        .len(),
        1
    );
}

#[test]
fn a_debugger_import_says_what_it_is() {
    let m = findings("a.py", "import pdb\n", "", "no-debugger");
    assert_eq!(m.len(), 1);
    assert!(!m[0].contains("call"), "{m:?}");
}
