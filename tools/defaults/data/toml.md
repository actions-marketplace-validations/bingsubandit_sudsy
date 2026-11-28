# toml: evidence for the format defaults

Corpus: 35 of 35 projects, 184 files swept (1 rejected by the formatter). Under the defaults 107 files and 3768 lines change (the offset every value shares). 22 runs in 7.3 s with `sudsy 0.0.4`.

Configs: 11 of 35 projects have a config file of a tool that maps to an option (editorconfig 11).
Reference tool: taplo 0.10; guides: Cargo Book / rustfmt ecosystem, TOML spec examples.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| align_comments | false | false (0.26%) | 0.0% | none |  | tool=true; preset:toml/taplo-compat=true |  |
| array_bracket_spacing | false | false (19.97%) | 0.0% | clear |  | tool=true; preset:toml/taplo-compat=false |  |
| bracket_spacing | true | true (25.37%) | 0.0% | clear |  | tool=true; preset:toml/taplo-compat=true |  |
| collapse | preserve | always (44.53%) | % | clear |  | tool=always (array_auto_collapse true); preset:toml/taplo-compat=always |  |
| end_of_line | auto | lf (79.86%) | % | clear | lf:11 | preset:toml/taplo-compat=lf |  |
| final_newline | true | true (4.39%) | 0.0% | clear | true:10 | preset:toml/taplo-compat=true |  |
| indent_size | 2 | 4 (9.21%) **<** | 9.21% | clear | 4:6, 2:5 | tool=2; toml=2; preset:toml/taplo-compat=2 |  |
| indent_style | space | space (25.24%) | 0.0% | clear | space:11 | tool=space; preset:toml/taplo-compat=space |  |
| line_width | 80 | 120 (4.23%) **<** | 13.43% | clear | 100:1, 79:1, 88:1 | tool=80; preset:toml/taplo-compat=80 | monotone: a larger value keeps more of the source |
| max_blank_lines | 1 | 2 (0.37%) | 0.37% | clear |  | tool=2; preset:toml/taplo-compat=2 | monotone: a larger value keeps more of the source |
| trailing_commas | multiline | multiline (2.43%) | 0.0% | weak |  | tool=multiline; preset:toml/taplo-compat=multiline |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 3768 | 3421 | 5059 | 5040 | space4 |
