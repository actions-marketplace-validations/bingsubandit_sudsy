# python: evidence for the format defaults

Corpus: 49 of 49 projects, 481 files swept (0 rejected by the formatter). Under the defaults 201 files and 9100 lines change (the offset every value shares). 39 runs in 38.4 s with `sudsy 0.0.4`.

Configs: 39 of 49 projects have a config file of a tool that maps to an option (black 4, editorconfig 20, flake8 8, ruff 26).
Reference tool: Black 26 / ruff format; guides: PEP 8, Google Python Style Guide.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| dialect | auto | ipython (tie: ipython, python) | % | none |  |  |  |
| end_of_line | auto | lf (92.98%) | % | clear | lf:18 | tool=keep first line break |  |
| final_newline | true | true (4.77%) | 0.0% | clear | true:19 | tool=true; pep8=true |  |
| indent_size | 4 | 4 (90.99%) | 0.0% | clear | 4:22, 2:1 | tool=4; pep8=4; google=4 |  |
| indent_style | space | space (91.2%) | 0.0% | clear | space:25 | tool=space; pep8=space; google=space |  |
| keep_final_semicolon | false | false (tie: false, true) | 0.0% | none |  |  |  |
| keep_statement_parentheses | false | false (tie: false, true) | 0.0% | none |  |  |  |
| line_width | 88 | 88 (10.06%) | 0.0% | clear | 88:17, 79:6, 100:4, 120:3 ... | tool=88; pep8=79; google=80 | monotone: a larger value keeps more of the source |
| magic_trailing_comma | respect | respect (14.51%) | 0.0% | clear | respect:4 | tool=respect |  |
| member_chain_indent | 0 | 0 (0.66%) | 0.0% | weak |  |  |  |
| member_chain_keep_accesses | always | always (0.07%) | 0.0% | weak |  |  |  |
| member_chain_min_groups | 2 | 2 (0.72%) | 0.0% | weak |  |  |  |
| member_chain_style | soft | soft (10.57%) | 0.0% | clear |  |  | crash/config error at grouped |
| module_docstring | true | false (0.65%) | 0.65% | weak |  |  |  |
| paren_line_end_parents | ['ExprAwait', 'StmtDelete', 'StmtAssert'] | not swept (list) | | | | | |
| quote_style | double | double (59.4%) | 0.0% | clear | double:4, preserve:2, single:1 | tool=double; pep8=no rule; google=consistent (single or double) |  |
| target_version | 3.14 | 3.10 (tie: 3.10, 3.9) | 1.76% | weak | 3.10:6, 3.11:6, 3.13:2, 3.9:1 |  |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 101041 | 9100 | 105899 | 103357 | space4 |
