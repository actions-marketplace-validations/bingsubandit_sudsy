# graphql: evidence for the format defaults

Corpus: 8 of 20 projects, 30 files swept (0 rejected by the formatter). Under the defaults 14 files and 987 lines change (the offset every value shares). 15 runs in 1.0 s with `sudsy 0.0.4`.

Small corpus (under 60 files): read the sweep as a hint only.

Configs: 13 of 20 projects have a config file of a tool that maps to an option (editorconfig 11, prettier 7).
Reference tool: Prettier 3; guides: GraphQL spec examples.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| bracket_spacing | true | true (2.57%) | 0.0% | weak | true:2, false:1 | tool=true |  |
| end_of_line | auto | lf (73.12%) | % | clear | lf:9, auto:1 |  |  |
| final_newline | true | true (1.69%) | 0.0% | weak | true:11 |  |  |
| indent_size | 2 | 2 (64.91%) | 0.0% | clear | 2:6, 4:2 | tool=2; spec=2 |  |
| indent_style | space | space (66.8%) | 0.0% | clear | space:7 |  |  |
| line_width | 80 | 120 (4.68%) **<** | 17.43% | clear | 120:3, 80:3, 100:1 | tool=80 | monotone: a larger value keeps more of the source |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 987 | 2813 | 2966 | 2973 | space2 |
