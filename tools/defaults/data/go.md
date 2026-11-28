# go: evidence for the format defaults

Corpus: 30 of 30 projects, 300 files swept (0 rejected by the formatter). Under the defaults 0 files and 0 lines change (the offset every value shares). 7 runs in 2.3 s with `sudsy 0.0.4`.

Configs: 9 of 30 projects have a config file of a tool that maps to an option (editorconfig 9).
Reference tool: gofmt; guides: Effective Go, Google Go Style Guide.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (100.0%) | % | clear | lf:8 |  |  |
| final_newline | true | false (tie: false, true) | 0.0% | none | true:6 | tool=true |  |
| generated_header_markers | ['code generated *do not edit.'] | not swept (list) | | | | | |
| indent_style | space | space (tie: space, tab) | 0.0% | none | space:6, tab:6 | tool=tab; effective=tab; google=tab |  |
| skip_generated_lint | true | false (tie: false, true) | 0.0% | none |  |  |  |
