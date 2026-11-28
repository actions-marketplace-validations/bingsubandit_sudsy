# c: evidence for the format defaults

Corpus: 31 of 31 projects, 307 files swept (0 rejected by the formatter). Under the defaults 286 files and 51430 lines change (the offset every value shares). 86 runs in 80.4 s with `sudsy 0.0.4`.

Configs: 16 of 31 projects have a config file of a tool that maps to an option (clang-format 9, editorconfig 13).
Reference tool: clang-format (LLVM style); guides: Google C++ Style Guide (clang-format Google), Mozilla, WebKit, Microsoft, Linux kernel coding style.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| access_modifier_outdent | 2 | 1 (tie: 1, 2, 3, 4) | 0.0% | none |  |  |  |
| align_after_open_bracket | align | always_break (tie: always_break, dont_align) | 0.13% | none | align:3, always_break:2, dont_align:2 | tool=align; google=align; mozilla=align; webkit=dont_align; microsoft=align |  |
| align_escaped_newlines | right | dont_align (0.08%) | 0.33% | weak | left:3, dont_align:1, right:1 |  |  |
| align_trailing_comments | true | true (0.03%) | 0.0% | none | false:2, true:2 |  |  |
| align_with_tabs | false | false (tie: false, true) | 0.0% | none |  |  |  |
| attach_case_block | true | true (0.1%) | 0.0% | none |  |  |  |
| bin_pack_arguments | true | false (tie: false, true) | 0.0% | none | true:4, false:1 | tool=true; google=true; mozilla=true; webkit=true; microsoft=true |  |
| bin_pack_parameters | true | false (tie: false, true) | 0.0% | none | false:3, true:2 | tool=true; google=true; mozilla=true; webkit=true; microsoft=true |  |
| brace_wrapping | [] | not swept (list) | | | | | |
| braced_list_padding | false | false (0.15%) | 0.0% | none |  |  |  |
| break_after_return_type | none | all (tie: all, all_definitions, none, top_level, top_level_definitions) | 0.0% | none | all_definitions:2, all:1, none:1 |  |  |
| break_before_binary_operators | none | all (tie: all, non_assignment, none) | 0.0% | none | none:3, non_assignment:1 | tool=none; google=none; mozilla=none; webkit=all; microsoft=none |  |
| break_constructor_initializers | before_colon | before_colon (tie: before_colon, before_comma) | 0.0% | none | before_colon:1 |  |  |
| break_template_declarations | multiline | multiline (tie: multiline, no, yes) | 0.0% | none |  |  |  |
| collapse_empty_blocks | false | false (0.01%) | 0.0% | none |  |  |  |
| column_list_min_commas | 5 | 10 (0.07%) | 0.07% | none |  |  |  |
| comment_keep_unicode_blanks | true | false (tie: false, true) | 0.0% | none |  |  |  |
| constructor_initializer_indent | 4 | 3 (tie: 3, 4, 5, 8) | 0.0% | none | 8:2, 4:1 |  |  |
| continuation_indent | 4 | 4 (0.32%) | 0.0% | weak | 4:3, 8:3, 16:1 | tool=4; google=4; mozilla=2; webkit=4; microsoft=4 |  |
| derive_pointer_alignment | false | true (0.6%) | 0.6% | weak | false:4 | tool=false; google=true; mozilla=false; webkit=false |  |
| empty_body_own_line | false | false (0.01%) | 0.0% | none |  |  |  |
| empty_line_before_access_modifier | logical_block | always (tie: always, logical_block, never) | 0.0% | none | logical_block:1 |  |  |
| end_of_line | auto | lf (48.66%) | % | clear | lf:6 |  |  |
| final_newline | true | true (0.58%) | 0.0% | weak | true:13 | tool=true |  |
| for_each_macros | ['foreach', 'Q_FOREACH', 'BOOST_FOREACH'] | not swept (list) | | | | | |
| indent_braces | false | false (tie: false, true) | 0.0% | none |  |  |  |
| indent_case_labels | false | true (0.15%) | 0.15% | none | false:4, true:1 | tool=false; google=true; mozilla=true; webkit=false; microsoft=false |  |
| indent_goto_labels | true | false (0.01%) | 0.01% | none | false:1, true:1 | tool=true |  |
| indent_pp_directives | none | all runs failed | | |  |  | |
| indent_size | 2 | 4 (14.92%) **<** | 14.92% | clear | 4:5, 8:5, 2:3, 3:1 | tool=2; google=2; mozilla=2; webkit=4; microsoft=4; linux=8 |  |
| indent_style | space | space (4.05%) | 0.0% | clear | space:9, tab:6 | tool=space; google=space; mozilla=space; webkit=space; microsoft=space; linux=tab |  |
| join_closing_angles | false | false (tie: false, true) | 0.0% | none |  |  |  |
| keep_blank_lines_at_end_of_blocks | false | true (0.03%) | 0.03% | none |  |  |  |
| keep_leading_blank_lines | true | true (0.02%) | 0.0% | none |  |  |  |
| keep_split_declarations | true | false (tie: false, true) | 0.0% | none |  |  |  |
| line_width | 80 | 80 (0.21%) | 0.0% | weak | 80:5, 100:2, 109:1, 79:1 ... | tool=80; google=80; mozilla=80; webkit=no limit (0); microsoft=120; linux=80 | monotone: a larger value keeps more of the source |
| max_blank_lines | 1 | 2 (0.88%) | 0.88% | clear | 1:4, 2:2 | tool=1; google=1; mozilla=1; webkit=1; microsoft=1 | monotone: a larger value keeps more of the source |
| namespace_indentation | none | none (1.17%) | 0.0% | weak | none:1 | tool=none; google=none; mozilla=none; webkit=inner; microsoft=none |  |
| penalty_return_type | 60 | 120 (tie: 120, 59, 60, 61) | 0.0% | none |  |  |  |
| pointer_alignment | right | right (4.33%) | 0.0% | clear | right:7 | tool=right; google=left; mozilla=left; webkit=left; microsoft=right |  |
| pointer_qualifier_words | ['noexcept', 'override', 'final', 'requires'] | not swept (list) | | | | | |
| short_case_labels | false | false (tie: false, true) | 0.0% | none | false:5 |  |  |
| short_enums | true | true (0.02%) | 0.0% | none |  |  |  |
| short_functions | all | empty (tie: empty, none) | 0.16% | none | none:4, all:1, empty:1 | tool=all; google=all; mozilla=inline; webkit=all; microsoft=all |  |
| short_ifs | never | never (0.47%) | 0.0% | weak | never:1 | tool=never; google=without_else; mozilla=never; webkit=without_else; microsoft=never |  |
| short_lambdas | all | all (tie: all, empty, inline, none) | 0.0% | none | none:2 |  |  |
| short_loops | false | true (0.01%) | 0.01% | none | false:6 | tool=false; google=true; mozilla=false; webkit=false |  |
| space_after_cast | false | false (0.35%) | 0.0% | weak | false:3, true:1 |  |  |
| space_before_parens | control_statements | always (tie: always, control_statements, never) | 0.0% | none | control_statements:3 | tool=control_statements; google=control_statements; mozilla=control_statements; webkit=control_statements; microsoft=control_statements |  |
| spaces_before_trailing_comments | 1 | 1 (0.18%) | 0.0% | weak | 1:5 |  |  |
| split_empty_braces | [] | not swept (list) | | | | | |
| wrap_lines | true | false (tie: false, true) | 0.0% | none |  |  |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 51430 | 43757 | 62424 | 53600 | space4 |
