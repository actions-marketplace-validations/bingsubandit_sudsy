# makefile: evidence for the format defaults

Corpus: 26 of 30 projects, 94 files swept (0 rejected by the formatter). Under the defaults 48 files and 475 lines change (the offset every value shares). 22 runs in 3.5 s with `sudsy 0.0.4`.

Configs: 10 of 30 projects have a config file of a tool that maps to an option (editorconfig 10).
Reference tool: GNU make; guides: GNU make manual.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| conditional_body_indent | keep | all runs failed | | |  |  | |
| continued_block_words | ['if', 'then', 'else', 'elif', 'fi', 'for', 'do', 'done', 'while', 'until', 'case', 'esac'] | not swept (list) | | | | | |
| continued_line_indent | keep | indent (2.61%) | % | weak |  | preset:makefile/mbake=first |  |
| end_of_line | auto | lf (94.84%) | % | clear | lf:5 |  |  |
| final_newline | true | true (15.33%) | 0.0% | clear | true:10 |  |  |
| indent_size | 2 | 2 (tie: 2, 4, 8) | 0.0% | none | 2:4, 8:2, 4:1 | gnu=8 |  |
| indent_style | space | space (tie: space, tab) | 0.0% | none | tab:6, space:5 | gnu=tab (recipe lines); preset:makefile/mbake=tab |  |
| keep_comment_gap | false | true (0.84%) | 0.84% | weak |  | preset:makefile/mbake=true |  |
| max_blank_lines | 2 | 3 (tie: 3, 4) | 0.21% | clear |  | gnu=no rule; preset:makefile/mbake=1 | monotone: a larger value keeps more of the source |
| space_around_assignment | true | true (63.29%) | 0.0% | clear |  |  |  |
| space_before_colon | false | false (70.97%) | 0.0% | clear |  |  |  |
| spaced_assignments | all | plain (22.32%) **<** | 22.32% | clear |  | preset:makefile/mbake=plain |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 475 | 475 | 475 | 475 | space2 |
