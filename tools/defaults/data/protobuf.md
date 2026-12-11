# protobuf: evidence for the format defaults

Corpus: 20 of 20 projects, 114 files swept (0 rejected by the formatter). Under the defaults 70 files and 1295 lines change (the offset every value shares). 12 runs in 3.2 s with `sudsy 0.0.4`.

Configs: 5 of 20 projects have a config file of a tool that maps to an option (editorconfig 5).
Reference tool: buf format; guides: Google Protocol Buffers Style Guide.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (91.92%) | % | clear | lf:4 |  |  |
| final_newline | true | true (7.17%) | 0.0% | clear | true:5 |  |  |
| indent_size | 2 | 2 (86.54%) | 0.0% | clear | 2:4, 4:2 | tool=2; google=2 |  |
| indent_style | space | space (87.05%) | 0.0% | clear | space:4 | tool=space; google=space |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 1295 | 9624 | 10029 | 9998 | space2 |
