# gradle: evidence for the format defaults

Corpus: 13 of 25 projects, 61 files swept (1 rejected by the formatter). Under the defaults 54 files and 1334 lines change (the offset every value shares). 14 runs in 1.9 s with `sudsy 0.0.4`.

Configs: 13 of 25 projects have a config file of a tool that maps to an option (editorconfig 13).
Reference tool: CodeNarc (no formatter); guides: Gradle docs examples, Android Gradle style.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (64.12%) | % | clear | lf:7 |  |  |
| final_newline | true | true (2.98%) | 0.0% | weak | true:13 |  |  |
| indent_size | 4 | 4 (15.41%) | 0.0% | clear | 4:4, 2:3 | gradle=4; android=4 |  |
| indent_style | space | space (15.99%) | 0.0% | clear | space:5, tab:1 | gradle=space; android=space |  |
| max_blank_lines | 1 | 2 (0.6%) | 0.6% | clear |  |  | monotone: a larger value keeps more of the source |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 1577 | 1334 | 2135 | 1588 | space4 |
