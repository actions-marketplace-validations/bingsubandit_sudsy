# shell: evidence for the format defaults

Corpus: 33 of 34 projects, 218 files swept (17 rejected by the formatter). Under the defaults 185 files and 15874 lines change (the offset every value shares). 20 runs in 9.2 s with `sudsy 0.0.4`.

Configs: 16 of 34 projects have a config file of a tool that maps to an option (editorconfig 16).
Reference tool: shfmt 3; guides: Google Shell Style Guide.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| binary_operator_line | end | start (0.2%) | 0.2% | none | end:1 | tool=end (-bn off); google=start (pipe at line start) |  |
| case_last_terminator | keep | all runs failed | | |  | tool=keep; preset:shell/shfmt=add | |
| comment_column | keep | all runs failed | | |  | preset:shell/shfmt=align | |
| end_of_line | auto | lf (47.09%) | % | clear | lf:11 |  |  |
| final_newline | true | true (1.24%) | 0.0% | weak | true:12 | tool=true; google=true |  |
| heredoc_indent | keep | all runs failed | | |  | preset:shell/shfmt=reindent | |
| indent_case_arms | true | true (3.38%) | 3.38% | clear | true:1 | tool=false; google=true; preset:shell/shfmt=false |  |
| indent_size | 2 | 2 (tie: 2, 4, 8) | 0.0% | none | 2:10, 5:1 | tool=tab (-i 0); google=2 |  |
| indent_style | space | space (2.13%) | 2.13% | weak | space:11, tab:3 | tool=tab; google=space; preset:shell/shfmt=tab |  |
| max_blank_lines | 1 | 2 (0.03%) | 0.03% | clear |  | tool=1 | monotone: a larger value keeps more of the source |
| space_redirects | false | true (0.16%) | 0.16% | none | true:1 | tool=false |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 10538 | 15536 | 18271 | 15874 | space2 |
