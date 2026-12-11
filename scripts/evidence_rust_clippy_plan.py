"""Plan of the Rust lint leg (docs/ai/design/rust-lint.md): classifies the clippy findings of scripts/evidence_rust_clippy.py
and ranks rule batches by the share of findings they cover.

Usage: python3 -I scripts/evidence_rust_clippy_plan.py WORK_DIR [--write]
  WORK_DIR holds findings-projects.tsv and findings-files.tsv. Prints the tables of the design page; `--write` writes the
  catalog docs/ai/parity/clippy.yaml (the default lints of `cargo clippy -- -W help` in WORK_DIR/help.txt, the lints seen).

Classes: S = syntax (the rule reads one file's tree: names, literals, shapes of statements and calls; a method-name check
that clippy makes on a receiver type counts as S when the name alone is a good proxy), R = names (scopes and uses of
a binding or item inside the crate, no types), T = types, traits or borrow information.
Unit: a finding counts once per (lint, file) so that one file with 710 casts does not decide a lint's weight; raw counts
are printed too. Excluded from the denominator: compile errors (E....), clippy lints outside the default groups (a source
file enabled them with an attribute) and rows that are no finding.
"""

import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

S, R, T = "syntax", "names", "types"
CLASS = {
    # clippy default groups
    "clippy::unnecessary_cast": S,  # 526 of 530: an integer literal cast (`1 as u32`); the other 4 are `x as T` with x: T
    "clippy::needless_borrows_for_generic_args": T,
    "clippy::bool_assert_comparison": S,
    "clippy::doc_lazy_continuation": S,
    "clippy::needless_borrow": T,
    "clippy::redundant_static_lifetimes": S,
    "clippy::collapsible_if": S,
    "clippy::needless_return": S,
    "clippy::io_other_error": S,
    "clippy::useless_vec": T,
    "clippy::unnecessary_map_or": S,
    "clippy::explicit_auto_deref": T,
    "clippy::new_without_default": S,
    "clippy::match_like_matches_macro": S,
    "clippy::precedence": S,
    "clippy::needless_lifetimes": S,
    "clippy::nonstandard_macro_braces": S,
    "clippy::byte_char_slices": S,
    "clippy::upper_case_acronyms": S,
    "clippy::get_first": S,
    "clippy::question_mark": S,
    "clippy::wrong_self_convention": S,
    "clippy::redundant_guards": S,
    "clippy::single_char_add_str": S,
    "clippy::crate_in_macro_def": S,
    "clippy::self_assignment": S,
    "clippy::redundant_closure": T,
    "clippy::doc_overindented_list_items": S,
    "clippy::manual_noop_waker": T,
    "clippy::useless_format": S,
    "clippy::ptr_arg": T,
    "clippy::unit_arg": T,
    "clippy::option_as_ref_deref": T,
    "clippy::needless_borrowed_reference": S,
    "clippy::manual_contains": S,
    "clippy::let_and_return": S,
    "clippy::identity_op": S,
    "clippy::derivable_impls": T,
    "clippy::type_complexity": S,
    "clippy::should_implement_trait": S,
    "clippy::unnecessary_unwrap": T,
    "clippy::useless_conversion": T,
    "clippy::needless_late_init": S,
    "clippy::assign_op_pattern": S,
    "clippy::chunks_exact_to_as_chunks": T,
    "clippy::match_ref_pats": S,
    "clippy::bool_comparison": S,
    "clippy::iter_cloned_collect": T,
    "clippy::borrow_deref_ref": T,
    "clippy::while_let_on_iterator": T,
    "clippy::useless_asref": T,
    "clippy::manual_map": S,
    "clippy::manual_strip": S,
    "clippy::single_match": S,
    "clippy::unnecessary_lazy_evaluations": S,
    "clippy::unnecessary_mut_passed": T,
    "clippy::write_with_newline": S,
    "clippy::missing_safety_doc": S,
    "clippy::needless_range_loop": S,
    "clippy::useless_borrows_in_formatting": T,
    "clippy::len_zero": S,
    "clippy::manual_swap": S,
    "clippy::assertions_on_constants": S,
    "clippy::map_identity": S,
    "clippy::writeln_empty_string": S,
    "clippy::approx_constant": S,
    "clippy::redundant_pattern": S,
    "clippy::redundant_field_names": S,
    "clippy::zero_ptr": S,
    "clippy::neg_multiply": S,
    "clippy::let_unit_value": T,
    "clippy::ok_expect": T,
    "clippy::unbuffered_bytes": T,
    "clippy::same_item_push": S,
    "clippy::collapsible_match": S,
    "clippy::unused_io_amount": T,
    "clippy::manual_checked_ops": S,
    "clippy::println_empty_string": S,
    # rustc lints on by default
    "dead_code": R,
    "unused_mut": T,  # a `&mut self` method call or a reborrow keeps the `mut`: the method's receiver type decides
    "non_camel_case_types": S,
    "non_upper_case_globals": S,
    "non_snake_case": S,
    "unused_variables": R,
    "missing_abi": S,
    "unused_imports": R,
    "unused_must_use": T,
    "deprecated": T,
    "unused_assignments": R,
    "while_true": S,
    "unknown_lints": S,
    "method_call_on_diverging_infer_var": T,
    "suspicious_runtime_symbol_definitions": S,
}
# not in the default set: a source file turned them on with an attribute
OFF = {
    "clippy::exhaustive_structs",
    "clippy::panic",
    "clippy::similar_names",
    "clippy::semicolon_if_nothing_returned",
}
# Sudsy rules that already do (part of) the lint for other languages (docs/ai/rules/rules.json): enabling one for Rust
# needs the grammar tags of its mechanism, which the Rust grammar does not have yet.
SHARED = {
    "clippy::bool_comparison": "boolean-literal-comparison",
    "clippy::bool_assert_comparison": "boolean-literal-comparison",
    "clippy::self_assignment": "no-self-assign",
    "clippy::collapsible_if": "collapsible-if (python)",
    "non_camel_case_types": "declared-name-pattern",
    "non_snake_case": "declared-name-pattern",
    "non_upper_case_globals": "declared-name-pattern",
    "clippy::upper_case_acronyms": "declared-name-pattern",
    "dead_code": "unused-private-member (csharp)",
    "unused_variables": "unused-variable",
    "unused_imports": "unused-import",
    "unused_assignments": "unused-assignment (csharp)",
    "while_true": "no-constant-condition (js)",
}


def load(work):
    rows = []
    for name in ("projects", "files"):
        for line in (work / f"findings-{name}.tsv").read_text().splitlines():
            a = line.split("\t", 5)
            if len(a) == 6:
                rows.append(a)
    return rows


def main():
    work = Path(sys.argv[1])
    rows = load(work)
    raw, pairs = Counter(), set()
    for src, f, ln, code, lv, msg in rows:
        if code in CLASS:
            raw[code] += 1
            pairs.add((code, src, f))
    per = Counter(code for code, _, _ in pairs)
    total_raw, total = sum(raw.values()), sum(per.values())
    print(
        f"findings in the default set: {total_raw} raw, {total} (lint, file) pairs; lints {len(per)}"
    )
    by_class = defaultdict(int)
    by_class_raw = defaultdict(int)
    for c, n in per.items():
        by_class[CLASS[c]] += n
        by_class_raw[CLASS[c]] += raw[c]
    for k in (S, R, T):
        print(
            f"{k}: {by_class[k]} pairs ({100 * by_class[k] / total:.1f}%), {by_class_raw[k]} raw ({100 * by_class_raw[k] / total_raw:.1f}%)"
        )
    print(
        "\nrank: lint, class, pairs, raw, cumulative pairs share, cumulative syntax-only share of syntax"
    )
    cum = 0
    for c, n in sorted(per.items(), key=lambda x: (CLASS[x[0]] == T, -x[1])):
        cum += n if CLASS[c] != T else 0
        print(
            f"{c}\t{CLASS[c]}\t{n}\t{raw[c]}\t{100 * cum / total:.1f}%\t{SHARED.get(c, '')}"
        )
    if "--write" in sys.argv:
        write(work, raw, per)


def write(work, raw, per):
    help_text = (work / "help.txt").read_text()
    default = []
    for line in help_text.splitlines():
        m = re.match(r"\s+(clippy::[a-z0-9-]+)\s+(warn|deny)\s", line)
        if m:
            default.append(m.group(1).replace("-", "_"))
    out = [
        'tool: "clippy"',
        'version: "0.1.99 (Rust 1.99.0, the toolchain of rust-toolchain.toml)"',
        'languages: ["rust"]',
        "rule-url: https://rust-lang.github.io/rust-clippy/rust-1.99.0/index.html#{id}",
        "sources:",
        '  - "https://doc.rust-lang.org/clippy/"',
        '  - "https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html"',
        'scope: "The default lints of `cargo clippy` 0.1.99: the groups correctness, suspicious, style, complexity and perf (`clippy::all`), and the rustc lints that are on by default. The groups pedantic, restriction, nursery, cargo and the allow-by-default rustc lints are out of scope. Findings: `scripts/evidence_rust_clippy.py` on the Rust corpus (12 projects built with cargo, and the batch 2 files that compile with std only); the plan and the classes are in docs/ai/design/rust-lint.md. A lint with no corpus finding is `deferred`; one that needs types is `deferred` with its class."',
        "entries:",
    ]
    seen = {}
    for code in sorted(CLASS):
        seen[code.removeprefix("clippy::")] = code
    names = [d.removeprefix("clippy::") for d in default]
    for n in sorted(
        set(names)
        | {c.removeprefix("clippy::") for c in CLASS if c.startswith("clippy::")}
    ):
        code = "clippy::" + n
        if code in CLASS:
            k, cnt = CLASS[code], per[code]
            if k == T:
                out.append(
                    f"  {n}: deferred | needs types ({cnt} (lint, file) pairs, {raw[code]} findings)"
                )
            else:
                out.append(
                    f"  {n}: planned | {k} ({cnt} (lint, file) pairs, {raw[code]} findings)"
                )
        else:
            out.append(f"  {n}: deferred | no corpus finding")
    for code in sorted(c for c in CLASS if "::" not in c):
        k, cnt = CLASS[code], per[code]
        out.append(
            f"  {code}: {'deferred' if k == T else 'planned'} | rustc lint, {k} ({cnt} (lint, file) pairs, {raw[code]} findings)"
        )
    with open("docs/ai/parity/clippy.yaml", "w", newline="\n") as o:
        o.write("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
