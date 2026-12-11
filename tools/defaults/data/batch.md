# batch: evidence for the format defaults

Corpus: 20 of 20 projects, 85 files swept (0 rejected by the formatter). Under the defaults 49 files and 1658 lines change (the offset every value shares). 16 runs in 2.4 s with `sudsy 0.0.4`.

Configs: 9 of 20 projects have a config file of a tool that maps to an option (editorconfig 9).
Reference tool: none; guides: none.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| command_case | lower | lower (71.82%) | 0.0% | clear |  |  |  |
| continued_indent | as_written | as_written (2.07%) | 0.0% | weak |  |  |  |
| end_of_line | auto | crlf (49.55%) | % | clear | lf:3, crlf:2 |  |  |
| final_newline | true | true (4.0%) | 0.0% | clear | true:9 |  |  |
| indent_conversion | as_written | as_written (27.22%) | 0.0% | clear |  |  |  |
| indent_size | 4 | 2 (tie: 2, 4, 8) | 0.0% | none | 4:3, 2:2 |  |  |
| max_blank_lines | 1 | 2 (2.59%) | 2.59% | clear |  |  | monotone: a larger value keeps more of the source |
| space_after_colons | true | false (0.3%) | 0.3% | weak |  |  |  |
