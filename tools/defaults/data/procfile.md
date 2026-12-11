# procfile: evidence for the format defaults

Corpus: 20 of 30 projects, 31 files swept (0 rejected by the formatter). Under the defaults 5 files and 13 lines change (the offset every value shares). 8 runs in 0.3 s with `sudsy 0.0.4`.

Small corpus (under 60 files): read the sweep as a hint only.

Configs: 8 of 30 projects have a config file of a tool that maps to an option (editorconfig 8).
Reference tool: none; guides: none.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | lf | lf (89.17%) | 0.0% | clear | lf:5 |  |  |
| final_newline | true | true (66.67%) | 0.0% | clear | true:8 |  |  |
| keep_final_newline | true | true (18.75%) | 0.0% | clear |  |  |  |
| max_blank_lines | 1 | 0 (tie: 0, 1, 2) | 0.0% | none |  |  | monotone: a larger value keeps more of the source |
