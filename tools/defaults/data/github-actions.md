# github-actions: evidence for the format defaults

Corpus: 38 of 40 projects, 219 files swept (0 rejected by the formatter). Under the defaults 58 files and 419 lines change (the offset every value shares). 25 runs in 7.5 s with `sudsy 0.0.4`.

Configs: 23 of 40 projects have a config file of a tool that maps to an option (editorconfig 23).
Reference tool: actionlint (no formatter); guides: GitHub Actions documentation examples.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| array_bracket_spacing | false | false (32.74%) | 0.0% | clear |  |  |  |
| blank_lines_after_key | preserve | all runs failed | | |  |  | |
| bracket_spacing | true | false (2.63%) | 2.63% | weak |  |  |  |
| comment_indent | preserve | all runs failed | | |  |  | |
| comment_spacing | 1 | 1 (61.91%) | 0.0% | clear |  |  |  |
| document_end | preserve | never (33.07%) | % | clear |  |  |  |
| document_start | preserve | never (31.72%) | % | clear |  |  |  |
| end_of_line | auto | lf (98.25%) | % | clear | lf:18 |  |  |
| final_newline | true | true (33.6%) | 0.0% | clear | true:23 |  |  |
| indent_size | 2 | 2 (98.03%) | 0.0% | clear | 2:19, 4:4 | docs=2 |  |
| line_width | 80 | 120 (0.25%) **<** | 6.44% | clear | 120:1, 80:1, 88:1 |  | monotone: a larger value keeps more of the source |
| max_blank_lines | 1 | 2 (0.48%) | 0.48% | clear |  |  | monotone: a larger value keeps more of the source |
| quote_style | preserve | single (25.52%) | % | clear |  | docs=mixed |  |
| sequence_indent | preserve | indented (92.03%) | % | clear |  |  |  |
