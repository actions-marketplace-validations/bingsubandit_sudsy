# java: evidence for the format defaults

Corpus: 42 of 42 projects, 420 files swept (0 rejected by the formatter). Under the defaults 334 files and 29978 lines change (the offset every value shares). 50 runs in 44.0 s with `sudsy 0.0.4`.

Configs: 20 of 42 projects have a config file of a tool that maps to an option (editorconfig 20).
Reference tool: google-java-format; guides: Google Java Style Guide, Oracle/Sun Code Conventions, AOSP Java style, Spring Framework code style.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| assignment_conditional | always | always (tie: always, binary_test) | 0.0% | none |  |  |  |
| assignment_indent | 2 | 2 (0.95%) | 0.0% | weak |  |  |  |
| assignment_layout | break | multiline (0.02%) | 0.02% | weak |  |  |  |
| binary_hug | never | never (0.02%) | 0.0% | none |  |  |  |
| binary_indent | 2 | 2 (0.53%) | 0.0% | weak |  |  |  |
| binary_operator_line | start | start (0.71%) | 0.0% | weak |  |  |  |
| conditional_indent | 2 | 2 (0.19%) | 0.0% | none |  |  |  |
| conditional_layout | indented | indented (0.01%) | 0.0% | none |  |  |  |
| end_of_line | auto | lf (49.4%) | % | clear | lf:12 |  |  |
| final_newline | true | true (1.38%) | 0.0% | weak | true:16, false:1 | tool=true |  |
| hug_first_argument | false | false (tie: false, true) | 0.0% | none |  |  |  |
| hug_last_argument | sole | never (0.0%) | 0.0% | none |  |  |  |
| indent_nested_binary | true | false (tie: false, true) | 0.0% | none |  |  |  |
| indent_size | 2 | 4 (24.21%) **<** | 24.21% | clear | 4:13, 2:6 | tool=2; google=2; oracle=4; aosp=4; spring=tab; preset:java/google=2 |  |
| indent_style | space | space (24.9%) | 0.0% | clear | space:14, tab:4 | tool=space; google=space; oracle=space; aosp=space; spring=tab |  |
| line_width | 100 | 120 (1.25%) | 1.25% | clear | 100:3, 120:3, 140:1 | tool=100; google=100; oracle=80; aosp=100; spring=90; preset:java/google=100 | monotone: a larger value keeps more of the source |
| member_chain_break_on_block | any | any (0.06%) | 0.0% | none |  |  |  |
| member_chain_head_calls | ['stream'] | not swept (list) | | | | | |
| member_chain_indent | 2 | 2 (0.56%) | 0.0% | weak |  |  |  |
| member_chain_keep_accesses | head | always (tie: always, head) | 0.0% | none |  |  |  |
| member_chain_min_calls | 2 | 2 (0.13%) | 0.0% | weak |  |  |  |
| member_chain_short_head | 4 | 8 (0.04%) | 0.05% | none |  |  |  |
| type_use_annotations | ['org.jspecify.annotations.Nullable', 'org.jspecify.annotations.NonNull', 'org.checkerframework.*.Nullable', 'org.checkerframework.*.NonNull'] | not swept (list) | | | | | |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 29978 | 22719 | 45653 | 39917 | space4 |
