# hcl: evidence for the format defaults

Corpus: 19 of 20 projects, 107 files swept (0 rejected by the formatter). Under the defaults 32 files and 205 lines change (the offset every value shares). 7 runs in 1.2 s with `sudsy 0.0.4`.

Configs: 8 of 20 projects have a config file of a tool that maps to an option (editorconfig 8).
Reference tool: terraform fmt; guides: HashiCorp Terraform style guide.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (97.78%) | % | clear | lf:7 |  |  |
| final_newline | true | false (3.41%) **<** | 3.41% | clear | true:8 | tool=true |  |
| indent_size | 2 | 2 (96.1%) | 0.0% | clear | 2:8 | tool=2; hashicorp=2 |  |
