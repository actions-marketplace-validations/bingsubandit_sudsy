# css: evidence for the format defaults

Corpus: 23 of 28 projects, 153 files swept (0 rejected by the formatter). Under the defaults 105 files and 7074 lines change (the offset every value shares). 17 runs in 5.2 s with `sudsy 0.0.4`.

Configs: 21 of 28 projects have a config file of a tool that maps to an option (biome 1, editorconfig 17, prettier 10).
Reference tool: Prettier 3 / stylelint-config-standard; guides: Google HTML/CSS Style Guide, stylelint-config-standard.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (81.66%) | % | clear | lf:17 |  |  |
| final_newline | true | true (1.49%) | 0.0% | weak | true:16 | tool=true; google=true |  |
| indent_size | 2 | 2 (64.33%) | 0.0% | clear | 2:12, 4:2 | tool=2; google=2; stylelint=2 |  |
| indent_style | space | space (63.35%) | 0.0% | clear | space:13, tab:3 | tool=space; google=space |  |
| line_width | 80 | 120 (0.71%) | 2.47% | weak | 100:4, 80:4, 120:1 | tool=80; google=80 | monotone: a larger value keeps more of the source |
| max_blank_lines | 1 | 1 (0.1%) | 0.0% | clear |  | tool=1; stylelint=1 | monotone: a larger value keeps more of the source |
| single_quote | false | false (14.63%) | 0.0% | clear | true:8 | tool=false; google=true; stylelint=false |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 7074 | 19830 | 21493 | 19303 | space2 |
