//! Other tools' suppression comments (`# noqa`, `// eslint-disable-line`, `# rubocop:disable`): the
//! marker words are grammar rows, the names after them are catalog entries mapped to Sudsy rules.

use provider_api::testing::lint;
use std::path::Path;

/// How many findings of `rule` the file has, with `rules` configured.
fn count(path: &str, text: &str, rules: &str, rule: &str) -> usize {
    let providers = languages::providers();
    let provider = providers
        .iter()
        .find(|p| p.file_matchers().iter().any(|m| m.matches(Path::new(path))))
        .expect("a provider handles the file");
    lint(provider.as_ref(), path, text, rules)
        .iter()
        .filter(|d| d.rule == rule)
        .count()
}

#[test]
fn eslint_comments_name_eslint_rules_and_keep_their_whole_words() {
    let on = "no-debugger: error";
    let n = |text: &str| count("a.js", text, on, "no-debugger");
    assert_eq!(n("debugger;\n"), 1);
    assert_eq!(n("// eslint-disable-next-line no-debugger\ndebugger;\n"), 0);
    assert_eq!(n("// eslint-disable-next-line\ndebugger;\n"), 0);
    assert_eq!(
        n("// eslint-disable-next-line no-debugger, no-console -- why\ndebugger;\n"),
        0
    );
    // another rule's name, or a name that maps to no Sudsy rule, silences nothing
    assert_eq!(n("// eslint-disable-next-line no-console\ndebugger;\n"), 1);
    assert_eq!(n("debugger; // eslint-disable-line no-debugger\n"), 0);
    // `eslint-disable-line` is not the block form: the next line is still reported
    assert_eq!(n("debugger; // eslint-disable-line\ndebugger;\n"), 1);
    assert_eq!(
        n("/* eslint-disable no-debugger */\ndebugger;\n/* eslint-enable */\ndebugger;\n"),
        1
    );
    assert_eq!(n("/* eslint-disable */\ndebugger;\ndebugger;\n"), 0);
    // typescript-eslint names carry their prefix
    assert_eq!(
        count(
            "a.ts",
            "// eslint-disable-next-line @typescript-eslint/no-explicit-any\nlet a: any;\n",
            "no-explicit-any: error",
            "no-explicit-any"
        ),
        0
    );
}

#[test]
fn noqa_names_ruff_codes_and_a_comment_may_hold_other_tools_first() {
    let on = "no-debugger: error";
    let n = |text: &str| count("a.py", text, on, "no-debugger");
    assert_eq!(n("breakpoint()\n"), 1);
    assert_eq!(n("breakpoint()  # noqa\n"), 0);
    assert_eq!(n("breakpoint()  # noqa: T100\n"), 0);
    assert_eq!(n("breakpoint()  # noqa: E501\n"), 1);
    assert_eq!(n("breakpoint()  # pylint: disable=x  # noqa: T100\n"), 0);
    assert_eq!(n("# ruff: noqa: T100\nbreakpoint()\nbreakpoint()\n"), 0);
    assert_eq!(n("# ruff: noqa: E501\nbreakpoint()\n"), 1);
}

#[test]
fn rubocop_directives_are_a_block_on_their_own_line_and_one_line_after_code() {
    let on = "no-empty-catch: error";
    let n = |text: &str| count("a.rb", text, on, "no-empty-catch");
    let empty = "begin\n  x\nrescue\nend\n";
    assert_eq!(n(empty), 1);
    assert_eq!(
        n("# rubocop:disable Lint/SuppressedException\nbegin\n  x\nrescue\nend\n"),
        0
    );
    assert_eq!(
        n(
            "# rubocop:disable Lint/SuppressedException\nbegin\n  x\nrescue\nend\n# rubocop:enable Lint/SuppressedException\nbegin\n  x\nrescue\nend\n"
        ),
        1
    );
    assert_eq!(
        n("begin\n  x\nrescue # rubocop:disable Lint/SuppressedException\nend\n"),
        0
    );
}
