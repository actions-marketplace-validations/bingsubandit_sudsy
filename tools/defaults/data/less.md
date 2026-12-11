# less: evidence for the format defaults

Corpus: 8 of 18 projects, 34 files swept (0 rejected by the formatter). Under the defaults 30 files and 1149 lines change (the offset every value shares). 17 runs in 1.4 s with `sudsy 0.0.4`.

Small corpus (under 60 files): read the sweep as a hint only.

Configs: 15 of 18 projects have a config file of a tool that maps to an option (editorconfig 13, prettier 8).
Reference tool: Prettier 3; guides: Google HTML/CSS Style Guide.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (86.1%) | % | clear | lf:14 |  |  |
| final_newline | true | true (1.96%) | 0.0% | weak | true:11, false:1 |  |  |
| indent_size | 2 | 2 (70.78%) | 0.0% | clear | 2:9, 4:3 | tool=2; google=2 |  |
| indent_style | space | space (74.13%) | 0.0% | clear | space:11, tab:2 |  |  |
| line_width | 80 | 100 (tie: 100, 120) **<** | 4.26% | clear | 100:5, 120:2, 80:1 | tool=80; google=80 | monotone: a larger value keeps more of the source |
| max_blank_lines | 1 | 2 (4.53%) **<** | 4.53% | clear |  |  | monotone: a larger value keeps more of the source |
| single_quote | false | true (1.22%) | 1.22% | weak | true:8 | tool=false; google=true |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 1149 | 3932 | 4503 | 4441 | space2 |
