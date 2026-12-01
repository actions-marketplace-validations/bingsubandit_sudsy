# C/C++ format: width-driven wrapping

Measured on clang-format 20.1.8, 6,639 files, 5,356 equal (80.7%); 85% is 5,644 (288 more).

## What the formatter does today

No width-driven break exists. The C/C++ formatter is the token flow of `core-format` (`shapes/flow.rs`): line breaks of the source stay, indentation hangs from the source. The options `bin_pack_*`, `penalty_return_type`, `break_before_binary_operators` and `break_constructor_initializers` are declared and read by no code. The comparison ignores wrap points (a gap inside one statement not next to a comment, brace or statement boundary), so 4,574 of the equal files break lines differently from the reference.

## What wrapping can win (measured on the gap records of the 1,309 differing files)

A record is wrap-explained when the formatter, run on the reference's own text, agrees with the reference at that gap (`orc` 0 in `PARITY_GAPS` output) and the gap has a line break on one side. Spacing records with `orc` 0 are not wrap: they come from the source spacing a `keep` row leaves.

- Files whose gaps are all wrap-explained: 192 (linux 89, folly 55, range-v3 24, sqlite 16, llvm 5, others 3). Perfect wrapping gives at most 5,334 + 192 = 5,526 (83.2%).
- 348 more files hold wrap-explained gaps beside other causes.
- Small causes: comment after `#else`/`#endif` (23 files; the reference's blanks follow no rule of the source blanks alone: 3 blanks give 1, 2 or 3), deduction guide `->` tight (8), `#include` inside a braced list (12, done), comment before a `case` (7, done).
- The wrap-explained contexts are thin: comments in braced lists ~45 files, in parameter lists ~25, brace after a wrapped signature ~35, binary and ternary comments ~25, the rest single constructs. No context holds more than 12 files alone; the greedy cover of the whole set has 40 causes of 4 to 12 files each.

So 85% is not reached by wrapping plus the small causes: perfect wrapping (192) and all small causes (~50) end near 83.9%; the 5,644 mark needs about 60 more files from the long tail of non-wrap causes (spacing, comment gaps, brace placement), each of 4 to 12 files.

## Plan

1. Landed here: refill of a hugged list (a list with a comment at a break): items pack per line behind a comma that has no comment, the line comment or comment line still ends the line (`Flow::packs`, shared; `wrap_lines` false keeps the source breaks). A comma with a trailing comment keeps the source break: refilling it moved the source-aligned comment gaps and made the second format unstable (15 SQLite files). Directive inside a braced list: the line behind it hangs one level. Comment before a `case` written deeper than the label stays at the body indent. Checkpoint: +23 files (5,311 to 5,334).
2. Next (not built): penalty layout of `Arguments`, `ParameterList`, `InitList`, template lists and binary chains with the declared options, over the shared fill and align docs; comments in the list keep their line, trailing comments align (`align_trailing_comments`). Each construct needs the reference's choice between breaking after the bracket and packing under it (penalties), which the shared engine has no analogue of; the expected win is half of the 192 pure files.
3. Then the long tail by greedy cover (`scripts/parity_gaps.py --steps`).

## Ranked plan to 85% (from `differences.yaml sets:`, 52 causes, 296 files; need 289)

Greedy cover on the gap records (`scripts/parity_gaps.py --steps`); the files are those a cause makes equal in the order of the list, so the sum is the cover, not a per-cause bound. Work order is files per unit of work.

| # | family | causes | files | shared code it needs |
|---|---|---|---|---|
| 1 | comment placement in lists and calls (comma, brace, `/*name=*/` comments in `InitList`, `Arguments`, `ParameterList`, `TemplateArguments`; comment ahead of a qualified name or keyword) | 22 | 120 | comment gap and own-line comment indent of a wrapped list (`comments.rs`, `flow.rs` packs): a comment takes the indent and the line the reference gives it inside a bracket list |
| 2 | spacing the source leaves (`, {` `, 1` in `InitList`, ternary `?` padding, `*` in `ParenGroup` and `Binary`) | 17 | 94 | the `[space]` rows of `format.rules` for list items and the conditional operator; ternary chain alignment is a wrap (`Ident|Question`: the reference pads a wrapped chain under its `?`) |
| 3 | brace placement (`{ }` against `{` `}` of an empty body, `) {` after a wrapped signature, `} else`) | 6 | 44 | the empty-body decision against `line_width` in `split_empty_braces` and the brace of a wrapped signature (needs the width-driven break of `ParameterList`) |
| 4 | statement join in directive bodies (`{ .f` designated lists in a macro body) | 5 | 27 | the payload layout of `directive-payload-layout`: break rules for braced lists in a body |
| 5 | blank lines before `{` of a block | 2 | 11 | a `[blank]` row |

Order: 3 and 5 first (two shared decisions), then 2 (rows), then 1 (the comment engine, the largest cover), then 4. Items 1 and 3 depend on the penalty layout of the bracket lists (plan item 2 above): without it a gap stays wrap-explained. The first step of the set is a design decision for the lead: build the penalty layout (the declared options `bin_pack_*`, `penalty_return_type`, `break_before_binary_operators` read by no code today), or take the long tail (families 1 and 2, 214 files) without it, which the gap records say covers about 60% of the need.
