# html: evidence for the format defaults

Corpus: 24 of 30 projects, 153 files swept (8 rejected by the formatter). Under the defaults 138 files and 14832 lines change (the offset every value shares). 30 runs in 9.2 s with `sudsy 0.0.4`.

Configs: 21 of 30 projects have a config file of a tool that maps to an option (editorconfig 20, prettier 8).
Reference tool: Prettier 3 / html-validate; guides: Google HTML/CSS Style Guide, WHATWG HTML spec examples.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| bracket_same_line | false | true (3.43%) **<** | 3.43% | clear | true:4, false:1 | tool=false |  |
| content_newline_with_attributes | false | false (6.65%) | 0.0% | clear |  |  |  |
| content_newline_with_elements | false | false (1.72%) | 0.0% | weak |  | preset:html/html-eslint-recommended=true |  |
| dialect | auto | template (0.61%) | % | weak |  | preset:html/html-eslint-recommended=template-open |  |
| embedded_language_formatting | auto | all runs failed | | |  | tool=auto | |
| end_of_line | auto | lf (22.43%) | % | clear | lf:18 |  |  |
| final_newline | true | true (0.58%) | 0.0% | weak | true:19 |  |  |
| indent_comment_lines | false | false (0.33%) | 0.0% | weak |  | preset:html/html-eslint-recommended=true |  |
| indent_expression_operands | false | false (tie: false, true) | 0.0% | none |  |  |  |
| indent_size | 2 | 2 (30.08%) | 0.0% | clear | 2:15, 4:5 | tool=2; google=2; preset:html/html-eslint-recommended=4 |  |
| indent_style | space | space (17.28%) | 0.0% | clear | space:18, tab:2 | tool=space; google=space |  |
| line_width | 80 | 120 (5.93%) **<** | 15.66% | clear | 80:3, 100:1, 120:1, 88:1 | tool=80; google=no limit | monotone: a larger value keeps more of the source |
| max_attributes_per_line | 0 | 0 (7.2%) | 0.0% | clear |  | preset:html/html-eslint-recommended=2 |  |
| self_closing_space | true | true (0.68%) | 0.0% | weak |  | preset:html/html-eslint-recommended=false |  |
| single_attribute_per_line | false | false (19.25%) | 0.0% | clear |  |  |  |
| void_element_style | selfclose | omit (0.57%) | 0.57% | weak |  | google=omit self-closing slash on void elements (HTML5); whatwg=either; preset:html/html-eslint-recommended=omit |  |
| whitespace_sensitivity | css | strict (5.6%) **<** | 5.6% | clear | css:1 | tool=css; preset:html/html-eslint-recommended=ignore |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 14832 | 21213 | 30150 | 17931 | space2 |
