# markdown: evidence for the format defaults

Corpus: 35 of 35 projects, 247 files swept (0 rejected by the formatter). Under the defaults 165 files and 7591 lines change (the offset every value shares). 8 runs in 11.8 s with `sudsy 0.0.4`.

Configs: 17 of 35 projects have a config file of a tool that maps to an option (editorconfig 17, prettier 1).
Reference tool: Prettier 3 (proseWrap preserve) / markdownlint; guides: markdownlint MD007, Google Markdown style guide.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| embedded_language_formatting | auto | all runs failed | | |  |  | |
| end_of_line | auto | lf (81.42%) | % | clear | lf:14 | preset:markdown/prettier-compat=lf |  |
| final_newline | true | true (2.19%) | 0.0% | weak | true:15, false:2 | tool=true; markdownlint=true; preset:markdown/prettier-compat=true |  |
| indent_size | 2 | 2 (30.58%) | 0.0% | clear | 2:10, 4:6 | tool=2; markdownlint=2; google=4 (nested lists); preset:markdown/prettier-compat=2 |  |
| keep_together_kinds | ['LinkDef', 'Html', 'Inline>Html'] | not swept (list) | | | | | |
