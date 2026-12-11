# scss: evidence for the format defaults

Corpus: 18 of 24 projects, 132 files swept (0 rejected by the formatter). Under the defaults 98 files and 4415 lines change (the offset every value shares). 17 runs in 4.3 s with `sudsy 0.0.4`.

Configs: 17 of 24 projects have a config file of a tool that maps to an option (editorconfig 14, prettier 8).
Reference tool: Prettier 3 / stylelint-config-standard-scss; guides: Google HTML/CSS Style Guide, stylelint-config-standard-scss.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (77.88%) | % | clear | lf:12 |  |  |
| final_newline | true | true (2.67%) | 0.0% | weak | true:14 |  |  |
| indent_size | 2 | 2 (67.97%) | 0.0% | clear | 2:13, 4:2 | tool=2; google=2; stylelint=2 |  |
| indent_style | space | space (70.2%) | 0.0% | clear | space:13, tab:1 |  |  |
| line_width | 80 | 120 (2.99%) **<** | 18.41% | clear | 100:8, 120:1 | tool=80; google=80 | monotone: a larger value keeps more of the source |
| max_blank_lines | 1 | 2 (0.07%) | 0.07% | clear |  | tool=1; stylelint=1 | monotone: a larger value keeps more of the source |
| single_quote | false | false (6.28%) | 0.0% | clear | true:8 | tool=false; google=true; stylelint=false |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 4415 | 13782 | 15495 | 14815 | space2 |
