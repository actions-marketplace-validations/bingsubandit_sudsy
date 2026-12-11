# xml: evidence for the format defaults

Corpus: 30 of 30 projects, 239 files swept (1 rejected by the formatter). Under the defaults 217 files and 14121 lines change (the offset every value shares). 16 runs in 9.8 s with `sudsy 0.0.4`.

Configs: 17 of 30 projects have a config file of a tool that maps to an option (editorconfig 17).
Reference tool: CSharpier XML / IDE defaults; guides: Visual Studio / MSBuild project files, Android resource XML.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| end_of_line | auto | lf (50.14%) | % | clear | lf:4, crlf:2 | preset:xml/csharpier-compat=auto |  |
| final_newline | true | true (0.87%) | 0.0% | weak | true:12, false:2 |  |  |
| indent_size | 2 | 2 (30.4%) | 0.0% | clear | 2:13, 4:8 | tool=2; msbuild=2; android=4; preset:xml/csharpier-compat=2 |  |
| indent_style | space | space (26.56%) | 0.0% | clear | space:13, tab:2 | tool=space; msbuild=space; android=space; preset:xml/csharpier-compat=space |  |
| line_width | 100 | 120 (8.45%) **<** | 8.45% | clear | 100:1 | tool=100; preset:xml/csharpier-compat=100 | monotone: a larger value keeps more of the source |
| max_blank_lines | 1 | 2 (0.07%) | 0.07% | weak |  | preset:xml/csharpier-compat=1 | monotone: a larger value keeps more of the source |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 14121 | 20290 | 24455 | 19227 | space2 |
