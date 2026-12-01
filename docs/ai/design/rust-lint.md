# Rust lint plan

Reference tool: clippy, default set (user decision 2026-12-01): the groups correctness, suspicious, style, complexity and perf (`clippy::all`), plus the rustc lints that are on by default. Catalog: [../parity/clippy.yaml](../parity/clippy.yaml) (508 lints of `cargo clippy -- -W help`: 66 `planned`, the rest `deferred`; no `rule` status yet). Preset when rules land: `rust/clippy`, off by default (Rust ships format-only).

Decision (user, 2026-12-01): Rust lint stays off for the release; Rust ships format-only. This page and the catalog are evidence for later; no preset is built.

## Evidence

Toolchain 1.99.0 (clippy 0.1.99, `rust-toolchain.toml`; `RUSTUP_TOOLCHAIN` pins it for projects that carry their own `rust-toolchain`). Run: `python3 -I scripts/evidence_rust_clippy.py <work> projects|files`, plan and tables: `python3 -I scripts/evidence_rust_clippy_plan.py <work> [--write]`.

- `projects`: the 12 batch 1 projects of `tests/conformance/fetch-rust-corpus.sh` at their pinned commits, `cargo clippy --workspace --all-targets --no-deps`. All 12 build, none is skipped. 949 findings, 924 of them in ripgrep; bat, fd, serde, anyhow and others run clippy in their CI and are nearly clean (alacritty 6, hyper 12, tokio 6, serde 1).
- `files`: the batch 2 single files (no `Cargo.toml`, test-data folders left out) with `clippy-driver --edition 2021 --crate-type lib`. Only files that compile with std alone are linted: 521 files are skipped (`skipped-files.tsv`: a missing crate or a type error stops rustc before the lints run). 1,095 findings in the others; one file (`kirjavascript/z80`) holds 710 of them.

Unit: one count per (lint, file) pair, so a file with 710 literal casts does not decide the weight of a lint; raw counts are given beside it. Left out of the denominator: compile errors (`E....`) and four clippy lints outside the default groups that source files enabled with an attribute. In the default set: 2,013 findings, 280 pairs, 93 lints (clippy 80, rustc 13).

## What the lints need

| Class  | Meaning                                                                                                               |       Pairs |  Raw findings |
| ------ | --------------------------------------------------------------------------------------------------------------------- | ----------: | ------------: |
| syntax | one file's tree: names, literals, shapes of statements, calls and signatures                                          | 170 (60.7%) | 1,371 (68.1%) |
| names  | scopes and uses of a binding or item inside the crate, no types (`dead_code`, unused variables, imports, assignments) |  38 (13.6%) |    171 (8.5%) |
| types  | types, traits, callee signatures or borrow information                                                                |  72 (25.7%) |   471 (23.4%) |

The class of each lint is in `CLASS` of `scripts/evidence_rust_clippy_plan.py` and in its catalog entry. A lint counts as syntax when the tree plus a name or literal decides it: `unnecessary_cast` (526 of its 530 findings are an integer literal cast, `1 as u32`; the 4 others need the type of the operand), `bool_assert_comparison`, `unnecessary_map_or` and `get_first` (the method name stands for the receiver type), `new_without_default`, `redundant_static_lifetimes`. The types class holds the two `needless_borrow` lints (28 pairs, 10%: a `&x` argument whose callee takes the value or a generic), `explicit_auto_deref`, `useless_conversion`, `redundant_closure`, `ptr_arg`, `unused_mut` (the receiver type of a `&mut self` method call decides), `useless_vec` and the rest of the 22 type lints.

## Reachability

Syntax alone reaches 60.7% of the pairs (68.1% raw). With names (a shared symbol index, [symbol-index.md](symbol-index.md)) 74.3% (76.6% raw). **The 85% bar is out of reach without types**: the missing 10.7 points are 30 pairs, and the biggest type lints (`needless_borrow`, `needless_borrows_for_generic_args`, `explicit_auto_deref`, together 33 pairs, 11.8%) need the signature of the callee, which can live in another file or crate. A type worker is not built here; the plan stops at the numbers for the lead's decision. Options for the lead: (a) take 74% as the bar for the language's first release (named gap: the type lints, 25.7%); (b) a signature-only resolver inside the crate (functions, methods and structs of the same crate; covers an unknown part of the 11.8%, to be measured before it is built); (c) the type worker.

Caveats of the sample: projects with clippy in their CI contribute almost nothing, the single files that compile without crates are small programs (a bias to beginner-style lints such as `redundant_static_lifetimes`, `collapsible_if`, `needless_return`), and a file whose lints are masked by an `#[allow]` in the source is counted as clean. The numbers are the ones of the corpus, not of all Rust code.

## Existing Sudsy rules

The Rust grammar (`grammars/rust.grammar`) has no role tags (`#function`, `#scope`, `#binding`, `#statement`, ...: it has the tags of the formatter only), so no shared rule applies to Rust today; the 30 rules that list Rust are the language-independent ones (`no-trailing-whitespace`, `max-line-length`, ...) and none of them is a clippy mapping. Rules that exist for other languages and match a clippy lint once the tags exist: `boolean-literal-comparison` (`bool_comparison`, `bool_assert_comparison`), `no-self-assign` (`self_assignment`), `collapsible-if` (Python today; the shared mechanism over `#if` tags), `declared-name-pattern` (`non_camel_case_types`, `non_snake_case`, `non_upper_case_globals`, `upper_case_acronyms`), `unused-variable`, `unused-import`, `unused-assignment` and `unused-private-member` (`dead_code`), the constant-condition rule (`while_true`). So the first batch is not pure data: it is the role tags of the Rust grammar, a shared-crate task.

## Plan

0. Role tags in `grammars/rust.grammar` for the kinds the rules below read (statements, `if`/`match`/closure/call expressions, items with names, bindings, literals); rows only, checked by codegen.
1. Existing shared rules over the tags: naming (`declared-name-pattern` with the Rust conventions: `non_camel_case_types`, `non_snake_case`, `non_upper_case_globals`, `upper_case_acronyms`), `no-self-assign`, `boolean-literal-comparison` (two lints), `while_true`: 8 lints, 15 pairs. The unused family and `dead_code` through the symbol index: 4 lints, 38 pairs. Together 53 pairs, 18.9%.
2. Seven pattern or small shared rules: `redundant_static_lifetimes` 27 pairs, `collapsible_if` 14, `new_without_default` 11, `unnecessary_map_or` 10, `io_other_error` 10, `match_like_matches_macro` 7, `doc_lazy_continuation` 7: 86 pairs; cumulative 139 pairs, 49.6%.
3. The other syntax lints with 2 pairs or more (`needless_lifetimes`, `needless_return`, `single_char_add_str`, `question_mark`, `get_first`, ...): 38 pairs; cumulative 177, 63.2%.
4. The syntax lints with one pair: 31 pairs; cumulative 208, 74.3% (the ceiling without types).

Every step is measured with `scripts/parity.sh coverage clippy` once a runner entry exists; the runner for this leg does not exist yet: the evidence script runs clippy per project and per file, a coverage run needs the same two modes (cargo for projects, `clippy-driver` for files), which the parity runner's `coverage` command cannot do today.
