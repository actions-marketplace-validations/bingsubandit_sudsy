# yaml: evidence for the format defaults

Corpus: 34 of 35 projects, 247 files swept (33 rejected by the formatter). Under the defaults 74 files and 1065 lines change (the offset every value shares). 25 runs in 7.4 s with `sudsy 0.0.4`.

Configs: 18 of 35 projects have a config file of a tool that maps to an option (editorconfig 12, prettier 7, yamllint 4).
Reference tool: Prettier 3 / yamllint 1.x; guides: yamllint default config, Kubernetes docs examples.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| array_bracket_spacing | false | false (4.83%) | 0.0% | clear | false:2 | tool=false; yamllint=false |  |
| blank_lines_after_key | preserve | all runs failed | | |  | preset:yaml/kubernetes=remove; preset:yaml/prettier-compat=remove | |
| bracket_spacing | true | false (1.22%) | 1.22% | weak | false:3, true:1 | tool=true; yamllint=false; preset:yaml/kubernetes=true; preset:yaml/yamllint=false; preset:yaml/prettier-compat=true |  |
| comment_indent | preserve | all runs failed | | |  | preset:yaml/yamllint=content | |
| comment_spacing | 1 | 1 (5.67%) | 0.0% | clear | 1:2 | tool=1; yamllint=2; preset:yaml/yamllint=2 |  |
| document_end | preserve | never (19.13%) | % | clear |  |  |  |
| document_start | preserve | never (8.27%) | % | clear | never:1 | tool=preserve; yamllint=always (warning); preset:yaml/kubernetes=preserve; preset:yaml/prettier-compat=preserve |  |
| end_of_line | auto | lf (92.99%) | % | clear | lf:8 | preset:yaml/kubernetes=lf; preset:yaml/yamllint=lf; preset:yaml/prettier-compat=lf |  |
| final_newline | true | true (16.67%) | 0.0% | clear | true:12, false:1 | tool=true; yamllint=true |  |
| indent_size | 2 | 2 (90.42%) | 0.0% | clear | 2:13, 4:2 | tool=2; yamllint=consistent; k8s=2; preset:yaml/kubernetes=2; preset:yaml/yamllint=2; preset:yaml/prettier-compat=2 |  |
| line_width | 80 | 120 (9.6%) **<** | 23.1% | clear | 120:3, 100:2, 110:2, 180:1 ... | tool=80; yamllint=80; preset:yaml/kubernetes=80; preset:yaml/yamllint=80; preset:yaml/prettier-compat=80 | monotone: a larger value keeps more of the source |
| max_blank_lines | 1 | 2 (1.03%) | 1.03% | clear | 1:1 | tool=1; yamllint=2; preset:yaml/kubernetes=1; preset:yaml/yamllint=2; preset:yaml/prettier-compat=1 | monotone: a larger value keeps more of the source |
| quote_style | prefer_double | double (tie: double, prefer_double) | % | clear | single:6 | tool=double (singleQuote false); yamllint=any; preset:yaml/kubernetes=prefer_double; preset:yaml/yamllint=preserve; preset:yaml/prettier-compat=prefer_double |  |
| sequence_indent | indented | indented (27.82%) | % | clear | indented:1 | tool=indented; yamllint=indented (indent-sequences true); k8s=indented; preset:yaml/kubernetes=indented; preset:yaml/yamllint=indented; preset:yaml/prettier-compat=indented |  |
