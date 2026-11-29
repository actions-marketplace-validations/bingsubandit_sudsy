# vue: evidence for the format defaults

Corpus: 21 of 24 projects, 165 files swept (0 rejected by the formatter). Under the defaults 151 files and 5931 lines change (the offset every value shares). 28 runs in 8.7 s with `sudsy 0.0.4`.

Configs: 20 of 24 projects have a config file of a tool that maps to an option (editorconfig 16, prettier 8).
Reference tool: Prettier 3 / eslint-plugin-vue; guides: Vue Style Guide + vue/html-indent.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| bracket_same_line | true | false (4.66%) | 0.0% | clear | false:1 |  |  |
| content_newline_with_attributes | false | false (2.1%) | 0.0% | weak |  | preset:html/eslint-plugin-vue-recommended=true |  |
| content_newline_with_elements | false | false (0.1%) | 0.0% | none |  |  |  |
| embedded_language_formatting | auto | all runs failed | | |  |  | |
| end_of_line | auto | lf (59.84%) | % | clear | lf:15 |  |  |
| final_newline | true | true (2.69%) | 0.0% | weak | true:15 |  |  |
| indent_comment_lines | false | false (tie: false, true) | 0.0% | none |  |  |  |
| indent_expression_operands | false | false (0.03%) | 0.0% | none |  | preset:html/eslint-plugin-vue-recommended=true |  |
| indent_script_and_style | false | false (39.5%) | 0.0% | clear |  |  |  |
| indent_size | 2 | 2 (34.99%) | 0.0% | clear | 2:13, 4:2 | tool=2; vue=2 |  |
| indent_style | space | space (31.12%) | 0.0% | clear | space:14, tab:1 | tool=space; vue=space |  |
| line_width | 80 | 100 (4.64%) **<** | 5.04% | clear | 100:3, 120:2, 80:2, 250:1 | tool=80 | monotone: a larger value keeps more of the source |
| max_attributes_per_line | 0 | 0 (7.34%) | 0.0% | clear |  |  |  |
| self_closing_space | true | true (3.51%) | 0.0% | clear |  |  |  |
| single_attribute_per_line | false | false (21.03%) | 0.0% | clear |  | preset:html/eslint-plugin-vue-recommended=true |  |
| void_element_style | selfclose | selfclose (0.34%) | 0.0% | weak |  |  |  |
| whitespace_sensitivity | strict | css (0.02%) | 0.0% | weak |  | preset:html/eslint-plugin-vue-recommended=ignore |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 5931 | 9123 | 10290 | 8611 | space2 |
