# php: evidence for the format defaults

Corpus: 35 of 35 projects, 350 files swept (0 rejected by the formatter). Under the defaults 213 files and 4847 lines change (the offset every value shares). 16 runs in 11.3 s with `sudsy 0.0.4`.

Configs: 31 of 35 projects have a config file of a tool that maps to an option (editorconfig 31, php-cs-fixer 5).
Reference tool: PHP-CS-Fixer @PSR12 / Laravel Pint; guides: PSR-12, PER Coding Style 2.0, Symfony coding standards.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| declaration_brace | next_line | next_line (38.61%) | 0.0% | clear | same_line:1 | tool=next_line; psr12=next_line; percs=next_line; symfony=next_line |  |
| end_of_line | auto | lf (89.35%) | % | clear | lf:29 | psr12=lf |  |
| final_newline | true | true (6.12%) | 0.0% | clear | true:31 | psr12=true; percs=true |  |
| indent_size | 4 | 4 (84.75%) | 0.0% | clear | 4:28, 2:4 | tool=4; psr12=4; percs=4; symfony=4 |  |
| indent_style | space | space (85.3%) | 0.0% | clear | space:29, tab:3 | tool=space; psr12=space; percs=space; symfony=space |  |
| line_width | 120 | 100 (tie: 100, 120, 80) | 0.0% | none |  | psr12=120 (soft); percs=120 (soft); symfony=no rule | monotone: a larger value keeps more of the source |
| trailing_commas | multiline | never (1.69%) | 1.69% | weak | multiline:5 | tool=multiline (Pint); percs=multiline; symfony=multiline |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 31782 | 4847 | 32625 | 32983 | space4 |
