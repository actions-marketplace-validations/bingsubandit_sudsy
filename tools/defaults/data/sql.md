# sql: evidence for the format defaults

Corpus: 21 of 30 projects, 112 files swept (28 rejected by the formatter). Under the defaults 105 files and 7798 lines change (the offset every value shares). 35 runs in 9.4 s with `sudsy 0.0.4`.

Configs: 16 of 30 projects have a config file of a tool that maps to an option (editorconfig 15, sqlfluff 1).
Reference tool: sqlfluff; guides: Simon Holywell's SQL Style Guide, dbt Labs style guide.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| alter_table_indent | false | true (0.53%) | 0.53% | weak |  |  |  |
| block_indent | false | false (5.48%) | 0.0% | clear |  |  |  |
| comma_position | trailing | trailing (14.27%) | 0.0% | clear |  | tool=trailing; holywell=trailing; dbt=trailing |  |
| dialect | ansi | mysql (8.3%) **<** | 11.43% | clear | ansi:1 | tool=ansi |  |
| end_of_line | auto | lf (44.36%) | % | clear | lf:9, crlf:1 |  |  |
| final_newline | true | true (0.54%) | 0.0% | weak | true:12, false:1 |  |  |
| function_case | consistent | lower (0.34%) | % | weak |  | tool=consistent; holywell=upper; dbt=lower |  |
| identifier_case | consistent | lower (12.26%) | % | clear |  | tool=consistent; holywell=lower; dbt=lower |  |
| indent_size | 4 | 4 (10.02%) | 0.0% | clear | 4:5, 2:3 | tool=4; holywell=4; dbt=4 |  |
| indent_style | space | space (12.01%) | 0.0% | clear | space:8, tab:3 | tool=space; holywell=space; dbt=space |  |
| keyword_case | consistent | upper (16.26%) | % | clear |  | tool=consistent; holywell=upper; dbt=lower |  |
| line_width | 80 | 120 (8.44%) **<** | 16.5% | clear | 120:1 | tool=80; dbt=80 | monotone: a larger value keeps more of the source |
| literal_case | consistent | lower (0.32%) | % | weak |  | tool=consistent; holywell=upper; dbt=lower |  |
| type_case | consistent | lower (6.07%) | % | clear |  | tool=consistent; holywell=upper; dbt=lower |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 8666 | 7798 | 9387 | 8862 | space4 |
