# json: evidence for the format defaults

Corpus: 34 of 34 projects, 252 files swept (9 rejected by the formatter). Under the defaults 97 files and 8609 lines change (the offset every value shares). 22 runs in 7.7 s with `sudsy 0.0.4`.

Configs: 28 of 34 projects have a config file of a tool that maps to an option (biome 1, editorconfig 27, prettier 10).
Reference tool: Prettier 3 / Biome; guides: Google JSON Style Guide, RFC 8259 examples.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| array_bracket_spacing | false | false (3.79%) | 0.0% | clear |  | preset:json/prettier-compat=false; preset:json/biome=false; preset:json/dprint=false |  |
| bracket_spacing | true | true (0.8%) | 0.0% | weak | false:3 | tool=true; preset:json/prettier-compat=true; preset:json/biome=true; preset:json/dprint=true |  |
| collapse | opening_break | opening_break (24.69%) | % | clear |  | preset:json/prettier-compat=opening_break; preset:json/biome=opening_break; preset:json/dprint=opening_break |  |
| dialect | auto | json (0.69%) | % | weak |  |  |  |
| end_of_line | auto | lf (73.96%) | % | clear | lf:19 | preset:json/prettier-compat=lf; preset:json/biome=lf; preset:json/dprint=lf |  |
| final_newline | true | true (1.82%) | 0.0% | weak | true:25, false:1 | tool=true |  |
| indent_size | 2 | 2 (71.58%) | 0.0% | clear | 2:20, 4:4 | tool=2; google=2; preset:json/prettier-compat=2; preset:json/biome=2; preset:json/dprint=2 |  |
| indent_style | space | space (71.79%) | 0.0% | clear | space:22, tab:3 | tool=space (Biome: tab); google=space; preset:json/biome=tab |  |
| line_width | 80 | 120 (1.73%) **<** | 5.19% | clear | 80:4, 100:3, 120:1, 92:1 | tool=80; preset:json/prettier-compat=80; preset:json/biome=80; preset:json/dprint=120 | monotone: a larger value keeps more of the source |
| trailing_commas | never | never (1.36%) | 0.0% | weak |  | tool=never; google=never; preset:json/prettier-compat=never; preset:json/biome=never; preset:json/dprint=never |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 8609 | 30288 | 34340 | 30515 | space2 |
