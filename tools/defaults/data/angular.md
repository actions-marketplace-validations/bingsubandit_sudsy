# angular: evidence for the format defaults

Corpus: 13 of 19 projects, 78 files swept (0 rejected by the formatter). Under the defaults 72 files and 3622 lines change (the offset every value shares). 27 runs in 5.2 s with `sudsy 0.0.4`.

Configs: 18 of 19 projects have a config file of a tool that maps to an option (editorconfig 17, prettier 15).
Reference tool: Prettier 3 (angular parser); guides: Angular style guide / angular/angular .prettierrc.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| bracket_same_line | false | true (3.29%) **<** | 3.29% | clear | false:1 |  |  |
| content_newline_with_attributes | false | false (6.02%) | 0.0% | clear |  |  |  |
| content_newline_with_elements | false | false (1.04%) | 0.0% | weak |  |  |  |
| embedded_language_formatting | auto | all runs failed | | |  |  | |
| end_of_line | auto | lf (55.85%) | % | clear | lf:8 |  |  |
| final_newline | true | true (2.0%) | 0.0% | weak | true:15, false:1 |  |  |
| indent_comment_lines | false | false (tie: false, true) | 0.0% | none |  |  |  |
| indent_expression_operands | false | false (tie: false, true) | 0.0% | none |  |  |  |
| indent_size | 2 | 2 (55.42%) | 0.0% | clear | 2:16, 4:2 | tool=2; angular=2 |  |
| indent_style | space | space (49.35%) | 0.0% | clear | space:16, tab:1 | tool=space; angular=space |  |
| line_width | 80 | 120 (13.84%) **<** | 37.63% | clear | 100:7, 120:4, 140:1, 250:1 ... | tool=80; angular=120 | monotone: a larger value keeps more of the source |
| max_attributes_per_line | 0 | 0 (11.09%) | 0.0% | clear |  |  |  |
| self_closing_space | true | true (1.71%) | 0.0% | weak |  |  |  |
| single_attribute_per_line | false | false (32.96%) | 0.0% | clear |  |  |  |
| void_element_style | selfclose | omit (0.03%) | 0.03% | none |  |  |  |
| whitespace_sensitivity | css | strict (0.5%) | 0.5% | clear |  |  |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 3622 | 8124 | 10776 | 7151 | space2 |
