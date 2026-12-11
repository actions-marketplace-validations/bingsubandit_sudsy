# js: evidence for the format defaults

Corpus: 50 of 50 projects, 488 files swept (4 rejected by the formatter). Under the defaults 443 files and 29276 lines change (the offset every value shares). 52 runs in 54.9 s with `sudsy 0.0.4`.

Configs: 45 of 50 projects have a config file of a tool that maps to an option (biome 4, editorconfig 36, prettier 24).
Reference tool: Prettier 3; guides: Airbnb JavaScript Style Guide, StandardJS, Google JavaScript Style Guide.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| arrow_parens | always | avoid (0.85%) | 0.85% | weak | avoid:11, always:2 | tool=always; airbnb=always; standard=as needed |  |
| assignment_conditional | binary_test | binary_test (0.19%) | 0.0% | none |  |  |  |
| assignment_destructure_kinds | ['ObjectPattern', 'ObjectAssignmentTarget'] | not swept (list) | | | | | |
| assignment_generic_closure_kinds | ['VariableDeclarator'] | not swept (list) | | | | | |
| assignment_indent | 1 | 1 (0.53%) | 0.0% | weak |  |  |  |
| assignment_layout | fluid | fluid (0.02%) | 0.0% | clear |  |  |  |
| assignment_op_token_skip_kinds | ['AssignmentExpression'] | not swept (list) | | | | | |
| binary_hug | statement | statement (0.17%) | 0.0% | weak |  |  |  |
| binary_indent | 1 | 1 (0.14%) | 0.0% | none |  |  |  |
| binary_operator_line | end | end (1.52%) | 0.0% | weak |  |  |  |
| bracket_same_line | false | false (0.26%) | 0.0% | none | true:2, false:1 | tool=false; airbnb=false |  |
| bracket_spacing | true | true (0.96%) | 0.0% | weak | false:7, true:1 | tool=true; airbnb=true; standard=true; google=false |  |
| conditional_indent | 1 | 1 (tie: 1, 2) | 0.0% | none |  |  |  |
| conditional_layout | chained | chained (0.39%) | 0.0% | weak |  |  |  |
| end_of_line | auto | lf (57.35%) | % | clear | lf:32, auto:1 | tool=lf; preset:js/biome=lf |  |
| final_newline | true | true (1.29%) | 0.0% | weak | true:35 | tool=true; airbnb=true; standard=true; google=true |  |
| hug_first_argument | true | true (0.36%) | 0.0% | weak |  |  |  |
| hug_last_argument | last | last (6.13%) | 0.0% | clear |  |  |  |
| indent_nested_binary | true | true (0.05%) | 0.0% | none |  |  |  |
| indent_size | 2 | 2 (44.11%) | 0.0% | clear | 2:29, 4:3 | tool=2; airbnb=2; standard=2; google=2 |  |
| indent_style | space | space (36.79%) | 0.0% | clear | space:29, tab:7 | tool=space; airbnb=space; standard=space; google=space; preset:js/biome=tab |  |
| jsx_single_quote | false | false (1.4%) | 0.0% | weak | false:1 | tool=false; airbnb=false |  |
| line_width | 80 | 100 (1.6%) **<** | 7.0% | clear | 100:8, 80:7, 120:1, 60:1 | tool=80; airbnb=100; standard=no limit; google=80 | monotone: a larger value keeps more of the source |
| member_chain_indent | 1 | 1 (1.21%) | 0.0% | weak |  |  |  |
| member_chain_min_calls | 3 | 2 (tie: 2, 3, 4, 6) | 0.0% | none |  |  |  |
| member_chain_short_head | 2 | 4 (0.0%) | 0.0% | none |  |  |  |
| member_chain_style | grouped | grouped (0.44%) | 0.0% | weak |  |  |  |
| quote_props | as_needed | all runs failed | | | preserve:1 | tool=as_needed; airbnb=as_needed; google=consistent | |
| quote_style | single | single (9.65%) | 9.65% | clear | single:18, double:5 | tool=double; airbnb=single; standard=single; google=single; preset:js/biome=double |  |
| rewrite_parenthesize_pairs | ['TSIntersectionType', 'TSUnionType', 'TSTypeQuery', 'TSArrayType'] | not swept (list) | | | | | |
| semi | true | true (11.96%) | 0.0% | clear | false:8, true:6 | tool=true; airbnb=true; standard=false; google=true |  |
| trailing_commas | all | all (0.73%) | 0.0% | clear | es5:11, all:8, none:2 | tool=all; airbnb=all (always-multiline); standard=none; google=all (multiline) |  |
| type_argument_complex_kinds | ['TSUnionType', 'TSIntersectionType', 'TSTypeLiteral'] | not swept (list) | | | | | |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 29276 | 52377 | 61063 | 46314 | space2 |
