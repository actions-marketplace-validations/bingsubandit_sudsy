# cpp: evidence for the format defaults

Corpus: 37 of 37 projects, 364 files swept (0 rejected by the formatter). Under the defaults 350 files and 45684 lines change (the offset every value shares). 86 runs in 95.4 s with `sudsy 0.0.4`.

Configs: 29 of 37 projects have a config file of a tool that maps to an option (clang-format 25, editorconfig 16).
Reference tool: clang-format (LLVM style); guides: Google C++ Style Guide (clang-format Google), Mozilla, WebKit, Microsoft, C++ Core Guidelines (no layout rules).

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| access_modifier_outdent | 2 | 1 (0.18%) | 0.19% | none |  | preset:cpp/google=1; preset:cpp/webkit=4; preset:cpp/chromium=1 |  |
| align_after_open_bracket | align | always_break (tie: always_break, dont_align) | 0.01% | none | align:8, always_break:2, dont_align:2 | tool=align; google=align; mozilla=align; webkit=dont_align; microsoft=align; preset:cpp/webkit=dont_align |  |
| align_escaped_newlines | right | dont_align (0.01%) | 0.12% | none | left:8, dont_align:2, right:1 | preset:cpp/google=left; preset:cpp/chromium=left |  |
| align_trailing_comments | true | false (0.03%) | 0.03% | none | true:6, false:4 |  |  |
| align_with_tabs | false | false (tie: false, true) | 0.0% | none |  |  |  |
| attach_case_block | true | false (0.42%) | 0.42% | weak |  |  |  |
| bin_pack_arguments | true | false (tie: false, true) | 0.0% | none | false:8, true:5 | tool=true; google=true; mozilla=true; webkit=true; microsoft=true; preset:cpp/mozilla=false |  |
| bin_pack_parameters | true | false (tie: false, true) | 0.0% | none | false:8, true:6 | tool=true; google=true; mozilla=true; webkit=true; microsoft=true; preset:cpp/mozilla=false; preset:cpp/chromium=false |  |
| brace_wrapping | [] | not swept (list) | | | | | |
| braced_list_padding | false | false (0.88%) | 0.0% | weak |  | preset:cpp/gnu=true; preset:cpp/mozilla=true; preset:cpp/webkit=true |  |
| break_after_return_type | none | all (tie: all, all_definitions, none, top_level, top_level_definitions) | 0.0% | none | none:9, all:1 | preset:cpp/gnu=all_definitions; preset:cpp/mozilla=top_level |  |
| break_before_binary_operators | none | all (tie: all, non_assignment, none) | 0.0% | none | none:7, all:2 | tool=none; google=none; mozilla=none; webkit=all; microsoft=none; preset:cpp/gnu=all; preset:cpp/webkit=all |  |
| break_constructor_initializers | before_colon | before_colon (tie: before_colon, before_comma) | 0.0% | none | before_colon:6, before_comma:1 | tool=before_colon; google=before_colon; mozilla=before_comma; webkit=before_comma; preset:cpp/mozilla=before_comma; preset:cpp/webkit=before_comma |  |
| break_template_declarations | multiline | yes (0.18%) | 0.18% | weak |  | preset:cpp/google=yes; preset:cpp/mozilla=yes; preset:cpp/chromium=yes |  |
| collapse_empty_blocks | false | false (0.1%) | 0.0% | none |  | preset:cpp/gnu=true; preset:cpp/google=true; preset:cpp/mozilla=true; preset:cpp/microsoft=true; preset:cpp/webkit=true; preset:cpp/chromium=true |  |
| column_list_min_commas | 5 | 10 (0.0%) | 0.0% | none |  |  |  |
| comment_keep_unicode_blanks | true | false (tie: false, true) | 0.0% | none |  |  |  |
| constructor_initializer_indent | 4 | 3 (tie: 3, 4, 5, 8) | 0.0% | none | 4:7, 8:3, 2:2 | preset:cpp/mozilla=2 |  |
| continuation_indent | 4 | 4 (0.03%) | 0.0% | weak | 4:8, 8:3, 2:1 | tool=4; google=4; mozilla=2; webkit=4; microsoft=4; preset:cpp/mozilla=2 |  |
| derive_pointer_alignment | false | true (8.54%) **<** | 8.54% | clear | false:15, true:1 | tool=false; google=true; mozilla=false; webkit=false; preset:cpp/google=true |  |
| empty_body_own_line | false | false (tie: false, true) | 0.0% | none |  | preset:cpp/gnu=true; preset:cpp/google=true; preset:cpp/mozilla=true; preset:cpp/microsoft=true; preset:cpp/webkit=true; preset:cpp/chromium=true |  |
| empty_line_before_access_modifier | logical_block | logical_block (0.0%) | 0.0% | none | logical_block:2 |  |  |
| end_of_line | auto | lf (58.67%) | % | clear | lf:11 |  |  |
| final_newline | true | true (0.47%) | 0.0% | weak | true:16 | tool=true |  |
| for_each_macros | ['foreach', 'Q_FOREACH', 'BOOST_FOREACH'] | not swept (list) | | | | | |
| indent_braces | false | false (tie: false, true) | 0.0% | none |  | preset:cpp/gnu=true |  |
| indent_case_labels | true | true (4.92%) | 4.92% | clear | false:8, true:6 | tool=false; google=true; mozilla=true; webkit=false; microsoft=false; preset:cpp/gnu=false; preset:cpp/google=true; preset:cpp/mozilla=true; preset:cpp/microsoft=false; preset:cpp/webkit=false; preset:cpp/chromium=true |  |
| indent_goto_labels | true | false (tie: false, true) | 0.0% | none | false:2, true:2 |  |  |
| indent_pp_directives | none | all runs failed | | |  | preset:cpp/mozilla=keep | |
| indent_size | 2 | 2 (35.48%) | 0.0% | clear | 4:14, 2:6, 8:1 | tool=2; google=2; mozilla=2; webkit=4; microsoft=4; preset:cpp/gnu=2; preset:cpp/google=2; preset:cpp/mozilla=2; preset:cpp/microsoft=4; preset:cpp/webkit=4; preset:cpp/chromium=2 |  |
| indent_style | space | space (39.38%) | 0.0% | clear | space:17, tab:4 | tool=space; google=space; mozilla=space; webkit=space; microsoft=space |  |
| join_closing_angles | false | false (0.0%) | 0.0% | none |  | preset:cpp/gnu=true; preset:cpp/google=true; preset:cpp/mozilla=true; preset:cpp/microsoft=true; preset:cpp/webkit=true; preset:cpp/chromium=true |  |
| keep_blank_lines_at_end_of_blocks | false | true (0.01%) | 0.01% | none |  |  |  |
| keep_leading_blank_lines | true | true (0.02%) | 0.0% | none |  |  |  |
| keep_split_declarations | true | false (tie: false, true) | 0.0% | none |  |  |  |
| line_width | 80 | 80 (0.51%) | 0.0% | weak | 120:3, 100:2, 80:2, 90:2 ... | tool=80; google=80; mozilla=80; webkit=no limit (0); microsoft=120; preset:cpp/gnu=79; preset:cpp/microsoft=120 | monotone: a larger value keeps more of the source |
| max_blank_lines | 1 | 2 (0.03%) | 0.03% | clear | 1:6, 2:3 | tool=1; google=1; mozilla=1; webkit=1; microsoft=1 | monotone: a larger value keeps more of the source |
| namespace_indentation | none | none (43.74%) | 0.0% | clear | none:8, all:4 | tool=none; google=none; mozilla=none; webkit=inner; microsoft=none; preset:cpp/webkit=inner |  |
| penalty_return_type | 60 | 120 (tie: 120, 59, 60, 61) | 0.0% | none |  | preset:cpp/google=200; preset:cpp/mozilla=200; preset:cpp/microsoft=1000; preset:cpp/chromium=200 |  |
| pointer_alignment | left | left (7.27%) | 7.27% | clear | left:11, middle:2, right:2 | tool=right; google=left; mozilla=left; webkit=left; microsoft=right; preset:cpp/gnu=right; preset:cpp/google=left; preset:cpp/mozilla=left; preset:cpp/microsoft=right; preset:cpp/webkit=left; preset:cpp/chromium=left |  |
| pointer_qualifier_words | ['noexcept', 'override', 'final', 'requires'] | not swept (list) | | | | | |
| short_case_labels | false | false (tie: false, true) | 0.0% | none | false:6, true:6 |  |  |
| short_enums | true | true (0.04%) | 0.0% | none |  | preset:cpp/microsoft=false |  |
| short_functions | all | all (tie: all, inline) | 0.0% | weak | inline:7, all:5, none:2, empty:1 | tool=all; google=all; mozilla=inline; webkit=all; microsoft=all; preset:cpp/mozilla=inline; preset:cpp/microsoft=none; preset:cpp/chromium=inline |  |
| short_ifs | never | without_else (0.05%) | 0.05% | none | without_else:3, never:2 | tool=never; google=without_else; mozilla=never; webkit=without_else; microsoft=never; preset:cpp/google=without_else |  |
| short_lambdas | all | all (tie: all, inline) | 0.0% | none | all:3, inline:3 | tool=all; google=all; mozilla=all; webkit=all |  |
| short_loops | false | false (0.07%) | 0.0% | none | false:6, true:4 | tool=false; google=true; mozilla=false; webkit=false; preset:cpp/google=true |  |
| space_after_cast | false | false (0.1%) | 0.0% | none | false:8 | preset:cpp/gnu=true |  |
| space_before_parens | control_statements | always (tie: always, control_statements, never) | 0.0% | none | control_statements:8, never:1 | tool=control_statements; google=control_statements; mozilla=control_statements; webkit=control_statements; microsoft=control_statements; preset:cpp/gnu=always |  |
| spaces_before_trailing_comments | 1 | 2 (0.39%) | 0.39% | weak | 1:6, 2:3 | preset:cpp/google=2; preset:cpp/chromium=2 |  |
| split_empty_braces | [] | not swept (list) | | | | | |
| wrap_lines | true | false (tie: false, true) | 0.0% | none |  | preset:cpp/webkit=false |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 45684 | 70810 | 84665 | 75360 | space2 |
