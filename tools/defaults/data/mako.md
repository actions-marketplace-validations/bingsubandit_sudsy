# mako: evidence for the format defaults

Corpus: 2 of 20 projects, 15 files swept (0 rejected by the formatter). Under the defaults 7 files and 14 lines change (the offset every value shares). 14 runs in 0.4 s with `sudsy 0.0.4`.

Small corpus (under 60 files): read the sweep as a hint only.

Configs: 7 of 20 projects have a config file of a tool that maps to an option (editorconfig 7).
Reference tool: none; guides: none.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (98.06%) | % | clear | lf:7 |  |  |
| final_newline | true | true (51.72%) | 0.0% | clear | true:7 |  |  |
| indent_conversion | spaces | as_written (tie: as_written, spaces) | 0.0% | clear |  |  |  |
| indent_size | 4 | 2 (tie: 2, 4, 8) | 0.0% | none | 4:6, 2:1 |  |  |
| keep_leading_blank_lines | false | false (tie: false, true) | 0.0% | none |  |  |  |
| max_blank_lines | 1 | 2 (92.86%) **<** | 92.86% | clear |  |  | monotone: a larger value keeps more of the source |
| space_after_hashes | true | false (tie: false, true) | 0.0% | none |  |  |  |
| space_after_percent | true | false (tie: false, true) | 0.0% | none |  |  |  |
