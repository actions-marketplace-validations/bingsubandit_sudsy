# dockerfile: evidence for the format defaults

Corpus: 28 of 35 projects, 109 files swept (2 rejected by the formatter). Under the defaults 76 files and 1790 lines change (the offset every value shares). 21 runs in 4.5 s with `sudsy 0.0.4`.

Configs: 14 of 35 projects have a config file of a tool that maps to an option (editorconfig 14).
Reference tool: hadolint (no formatter); guides: Docker best practices examples.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| binary_operator_line | start | start (4.12%) | 0.0% | clear |  |  |  |
| comment_space | false | false (tie: false, true) | 0.0% | none |  | preset:dockerfile/dockerfmt=true |  |
| end_of_line | auto | lf (76.33%) | % | clear | lf:9 |  |  |
| final_newline | true | true (4.89%) | 0.0% | clear | true:14 | docker=true |  |
| indent_case_arms | true | false (1.23%) | 1.23% | weak |  |  |  |
| indent_size | 2 | 2 (3.35%) | 3.35% | clear | 2:9, 4:3 | docker=4; preset:dockerfile/dockerfmt=4 |  |
| indent_style | space | space (20.76%) | 0.0% | clear | space:10 | docker=space |  |
| json_copy_as_words | false | false (0.28%) | 0.0% | none |  | preset:dockerfile/dockerfmt=true |  |
| keep_final_newline | false | false (tie: false, true) | 0.0% | none |  | preset:dockerfile/dockerfmt=true |  |
| key_value_pairs | false | false (2.61%) | 0.0% | weak |  | preset:dockerfile/dockerfmt=true |  |
| max_blank_lines | 1 | 2 (0.73%) | 0.73% | clear |  |  | monotone: a larger value keeps more of the source |
| space_redirects | true | true (0.83%) | 0.0% | weak |  |  |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 1730 | 1790 | 2356 | 2259 | space2 |
