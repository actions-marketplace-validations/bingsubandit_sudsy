# svelte: evidence for the format defaults

Corpus: 17 of 19 projects, 118 files swept (0 rejected by the formatter). Under the defaults 103 files and 6408 lines change (the offset every value shares). 28 runs in 7.9 s with `sudsy 0.0.4`.

Configs: 13 of 19 projects have a config file of a tool that maps to an option (editorconfig 9, prettier 9).
Reference tool: prettier-plugin-svelte; guides: Svelte docs examples (tabs in sv create).

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| bracket_same_line | true | false (0.7%) | 0.0% | weak |  |  |  |
| content_newline_with_attributes | false | false (5.88%) | 0.0% | clear |  |  |  |
| content_newline_with_elements | false | false (1.34%) | 0.0% | weak |  |  |  |
| embedded_language_formatting | auto | all runs failed | | |  |  | |
| end_of_line | auto | lf (49.19%) | % | clear | lf:7, auto:2 |  |  |
| final_newline | true | true (1.93%) | 0.0% | weak | true:9 |  |  |
| indent_comment_lines | false | false (0.31%) | 0.0% | weak |  |  |  |
| indent_expression_operands | false | false (tie: false, true) | 0.0% | none |  |  |  |
| indent_script_and_style | true | true (28.89%) | 0.0% | clear |  |  |  |
| indent_size | 2 | 2 (44.46%) | 0.0% | clear | 2:6, 4:1 | tool=2 |  |
| indent_style | space | space (29.36%) | 0.0% | clear | space:7, tab:6 | tool=space; svelte=tab (sv create template) |  |
| line_width | 80 | 100 (0.38%) **<** | 4.68% | clear | 100:5, 120:2, 200:1, 80:1 | tool=80 | monotone: a larger value keeps more of the source |
| max_attributes_per_line | 0 | 0 (7.75%) | 0.0% | clear |  |  |  |
| self_closing_space | true | true (1.72%) | 0.0% | weak |  |  |  |
| single_attribute_per_line | false | false (14.78%) | 0.0% | clear |  |  |  |
| void_element_style | selfclose | selfclose (1.08%) | 0.0% | weak |  |  |  |
| whitespace_sensitivity | strict | strict (0.31%) | 0.31% | weak |  |  |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 6408 | 11537 | 12787 | 9071 | space2 |
