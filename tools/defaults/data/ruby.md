# ruby: evidence for the format defaults

Corpus: 33 of 33 projects, 328 files swept (2 rejected by the formatter). Under the defaults 117 files and 695 lines change (the offset every value shares). 16 runs in 7.7 s with `sudsy 0.0.4`.

Configs: 19 of 33 projects have a config file of a tool that maps to an option (editorconfig 10, rubocop 10).
Reference tool: RuboCop 1.x; guides: Ruby Style Guide (rubocop), Standard Ruby.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (98.17%) | % | clear | lf:9 |  |  |
| final_newline | true | true (31.86%) | 0.0% | clear | true:10 | tool=true; community=true; standard=true |  |
| indent_size | 2 | 2 (97.75%) | 0.0% | clear | 2:10 | tool=2; community=2; standard=2 |  |
| indent_style | space | space (tie: space, tab) | 0.0% | none | space:9 | tool=space; community=space; standard=space |  |
| line_width | 120 | 100 (tie: 100, 120, 80) | 0.0% | none | 100:1, 120:1, 130:1, 150:1 ... | tool=120; community=120; standard=no limit | monotone: a larger value keeps more of the source |
| max_blank_lines | 1 | 2 (0.43%) | 0.43% | clear |  | tool=1; community=1; standard=1 | monotone: a larger value keeps more of the source |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 695 | 30847 | 32738 | 695 | space2 |
