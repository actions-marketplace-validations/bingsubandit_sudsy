# ini: evidence for the format defaults

Corpus: 19 of 28 projects, 49 files swept (0 rejected by the formatter). Under the defaults 26 files and 1059 lines change (the offset every value shares). 8 runs in 0.7 s with `sudsy 0.0.4`.

Small corpus (under 60 files): read the sweep as a hint only.

Configs: 11 of 28 projects have a config file of a tool that maps to an option (editorconfig 11).
Reference tool: none (EditorConfig / .gitconfig style); guides: none.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (78.71%) | % | clear | lf:11 |  |  |
| final_newline | true | true (3.64%) | 0.0% | clear | true:11 |  |  |
| max_blank_lines | 1 | 1 (1.12%) | 0.0% | clear |  |  | monotone: a larger value keeps more of the source |
| space_around_equals | true | false (16.43%) **<** | 16.43% | clear |  | tool=no rule (git config writes `key = value`) |  |
