# gitignore: evidence for the format defaults

Corpus: 36 of 40 projects, 88 files swept (0 rejected by the formatter). Under the defaults 7 files and 7 lines change (the offset every value shares). 7 runs in 0.7 s with `sudsy 0.0.4`.

Configs: 21 of 40 projects have a config file of a tool that maps to an option (editorconfig 21).
Reference tool: gitignore docs; guides: none.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (99.71%) | % | clear | lf:14 |  |  |
| final_newline | true | true (91.57%) | 0.0% | clear | true:20 | tool=true |  |
| max_blank_lines | 1 | 2 (14.29%) **<** | 14.29% | clear |  |  | monotone: a larger value keeps more of the source |
