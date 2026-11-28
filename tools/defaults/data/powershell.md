# powershell: evidence for the format defaults

Corpus: 18 of 19 projects, 105 files swept (0 rejected by the formatter). Under the defaults 84 files and 4451 lines change (the offset every value shares). 13 runs in 3.9 s with `sudsy 0.0.4`.

Configs: 9 of 19 projects have a config file of a tool that maps to an option (editorconfig 9).
Reference tool: PSScriptAnalyzer Invoke-Formatter; guides: PoshCode PowerShell Practice and Style.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (61.68%) | % | clear | crlf:3, lf:1 |  |  |
| final_newline | true | true (1.66%) | 0.0% | weak | true:9 |  |  |
| indent_size | 4 | 4 (62.7%) | 0.0% | clear | 4:7 | tool=4; poshcode=4 |  |
| indent_style | space | space (68.99%) | 0.0% | clear | space:7 | tool=space; poshcode=space |  |
| max_blank_lines | 10 | 10 (tie: 10, 9) | 0.0% | none |  |  | monotone: a larger value keeps more of the source |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 11932 | 4451 | 13837 | 14352 | space4 |
