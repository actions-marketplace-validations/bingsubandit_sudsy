# jupyter: evidence for the format defaults

Corpus: 24 of 25 projects, 76 files swept (0 rejected by the formatter). Under the defaults 58 files and 2496 lines change (the offset every value shares). 23 runs in 6.8 s with `sudsy 0.0.4`.

Configs: 0 of 25 projects have a config file of a tool that maps to an option (none).
Reference tool: nbformat (writes JSON with indent 1); guides: none.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| array_bracket_spacing | false | false (tie: false, true) | 0.0% | none |  |  |  |
| bracket_spacing | true | false (tie: false, true) | 0.0% | none |  |  |  |
| collapse | opening_break | always (tie: always, never, opening_break) | % | none |  |  |  |
| dialect | auto | json (tie: json, jsonc) | % | none |  |  |  |
| embedded_language_formatting | auto | all runs failed | | |  |  | |
| end_of_line | auto | lf (95.21%) | % | clear |  |  |  |
| final_newline | true | false (0.72%) | 0.72% | weak |  | tool=true |  |
| indent_size | 2 | 2 (tie: 2, 4, 8) | 0.0% | none |  | tool=1 |  |
| indent_style | space | space (tie: space, tab) | 0.0% | none |  |  |  |
| line_width | 80 | 100 (tie: 100, 120, 80) | 0.0% | none |  |  | monotone: a larger value keeps more of the source |
| trailing_commas | never | multiline (tie: multiline, never) | 0.0% | none |  |  |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 2496 | 2496 | 2496 | 2496 | space2 |
