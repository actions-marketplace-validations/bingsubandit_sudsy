# kotlin: evidence for the format defaults

Corpus: 32 of 32 projects, 319 files swept (0 rejected by the formatter). Under the defaults 272 files and 10504 lines change (the offset every value shares). 49 runs in 41.8 s with `sudsy 0.0.4`.

Configs: 23 of 32 projects have a config file of a tool that maps to an option (editorconfig 23).
Reference tool: ktlint 1.x (ktlint_official); guides: Kotlin coding conventions, Android Kotlin style guide.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| annotation_inline | single | single (0.45%) | 0.0% | weak |  |  |  |
| annotation_source_kinds | ['ValueParameter'] | not swept (list) | | | | | |
| assignment_conditional | always | always (tie: always, binary_test) | 0.0% | none |  |  |  |
| assignment_hug_except_kinds | ['Fun'] | not swept (list) | | | | | |
| assignment_hug_kinds | ['CollectionLiteralExpression', 'LabeledExpression', 'LambdaExpression'] | not swept (list) | | | | | |
| assignment_indent | 1 | 1 (8.35%) | 0.0% | clear |  |  |  |
| assignment_keep_break_kinds | ['Property', 'BinaryExpression', 'PropertyAccessor'] | not swept (list) | | | | | |
| assignment_layout | compact | compact (0.04%) | 21.45% | clear |  | preset:kotlin/ktlint=multiline |  |
| assignment_left_min_parameters | 2 | 1 (0.66%) | 0.66% | weak |  |  |  |
| assignment_left_unless_kinds | ['Colon'] | not swept (list) | | | | | |
| block_comment_keep_tight | true | false (tie: false, true) | 0.0% | none |  |  |  |
| class_signature_wrap_min_parameters | 1 | 2 (1.66%) | 1.66% | weak |  |  |  |
| class_signature_wrap_min_supertypes | 2 | 4 (0.09%) | 0.1% | weak |  |  |  |
| comment_reindent_lines | true | false (tie: false, true) | 0.0% | none |  |  |  |
| comment_space_exempt | ['//region', '//endregion', '//noinspection', '//language='] | not swept (list) | | | | | |
| comment_trim_lines | true | false (tie: false, true) | 0.0% | none |  |  |  |
| ctor_own_line_kinds | ['AnnotationEntry'] | not swept (list) | | | | | |
| curly_style | chain | chain (4.15%) | 0.0% | clear |  |  |  |
| end_of_line | auto | lf (68.57%) | % | clear | lf:12 |  |  |
| final_newline | true | true (2.43%) | 0.0% | weak | true:19 | tool=true |  |
| format_rules | ['curly', 'redundant-return-type', 'comment-space'] | not swept (list) | | | | | |
| function_signature_wrap_min_parameters | 4 | 4 (0.68%) | 2.97% | clear |  | preset:kotlin/ktlint=2 |  |
| indent_size | 4 | 4 (44.1%) | 0.0% | clear | 4:10, 2:7 | tool=4; conventions=4; android=4 |  |
| indent_style | space | space (53.69%) | 0.0% | clear | space:10 | tool=space; conventions=space; android=space |  |
| line_width | 120 | 140 (2.67%) | 0.0% | clear | 120:6, 100:3, 140:1, 150:1 ... | tool=140; conventions=120 (IDE default); android=100; preset:kotlin/ktlint=140 | monotone: a larger value keeps more of the source |
| member_chain_force_links | 4 | 8 (0.15%) | 0.52% | clear |  |  |  |
| member_chain_indent | 1 | 0 (tie: 0, 1, 2) | 0.0% | none |  |  |  |
| member_chain_min_calls | 2 | 2 (0.01%) | 0.0% | none |  |  |  |
| member_chain_style | grouped | grouped (0.02%) | 3.34% | clear |  | preset:kotlin/ktlint=wrapped |  |
| open_comment_inside_parents | ['Try', 'Catch', 'Finally'] | not swept (list) | | | | | |
| raw_string_calls | ['trimIndent', 'trimMargin'] | not swept (list) | | | | | |
| redundant_return_types | ['Unit'] | not swept (list) | | | | | |
| redundant_template_braces | ['LongStringTemplateEntry'] | not swept (list) | | | | | |
| semicolon_keep_parents | ['ClassBody', 'EnumEntry'] | not swept (list) | | | | | |
| settle_keywords | ['if', 'else', 'for', 'while'] | not swept (list) | | | | | |
| signature_wrap_annotated | true | true (0.03%) | 0.0% | none |  |  |  |
| single_block_comment_as_line | true | false (0.26%) | 0.26% | none |  |  |  |
| single_line_body_kinds | ['EnumEntry'] | not swept (list) | | | | | |
| trailing_comma_before | ['WhenEntry', '->'] | not swept (list) | | | | | |
| trailing_comma_last_entry | ['ClassBody', 'EnumEntry'] | not swept (list) | | | | | |
| trailing_commas | multiline | multiline (1.22%) | 0.0% | weak | multiline:10 | tool=multiline; conventions=multiline (recommended); android=multiline |  |
| wrapped_body_indent_words | ['constructor'] | not swept (list) | | | | | |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 18791 | 10504 | 22099 | 22683 | space4 |
