# cmake: evidence for the format defaults

Corpus: 25 of 25 projects, 138 files swept (0 rejected by the formatter). Under the defaults 113 files and 8895 lines change (the offset every value shares). 16 runs in 4.2 s with `sudsy 0.0.4`.

Configs: 11 of 25 projects have a config file of a tool that maps to an option (editorconfig 11).
Reference tool: cmake-format 0.6; guides: gersemi, Kitware CMake source style.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (48.03%) | % | clear | lf:6 |  |  |
| final_newline | true | true (1.13%) | 0.0% | weak | true:10 |  |  |
| indent_size | 4 | 4 (2.42%) | 0.0% | clear | 4:6, 2:5 | tool=2; gersemi=4; kitware=2 |  |
| indent_style | space | space (20.56%) | 0.0% | clear | space:10 | tool=space; gersemi=space; kitware=space |  |
| leading_argument_commands | ['set'] | not swept (list) | | | | | |
| line_width | 80 | 120 (10.87%) **<** | 27.94% | clear |  | tool=80; gersemi=80; kitware=80 | monotone: a larger value keeps more of the source |
| max_blank_lines | 1 | 2 (0.06%) | 0.06% | weak |  |  | monotone: a larger value keeps more of the source |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 9116 | 8895 | 12223 | 11197 | space4 |
