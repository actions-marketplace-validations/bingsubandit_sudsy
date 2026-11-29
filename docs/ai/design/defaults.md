# Format defaults

Every format default is the value that the evidence prefers, set before Sudsy has users. Evidence: [tools/defaults](../../../tools/defaults/README.md) (projects pinned by commit, a sweep of every option over 7,455 real files in 40 sections, the tools' config files, the reference tools' and guides' values; per language `tools/defaults/data/<section>.md`). A preset keeps a tool's own style by setting its values (`docs/ai/formatting/presets.md`); no code reads a preset name.

## Rule
- A default changes to the sweep winner when it changes at least 3% fewer lines than the current default on a corpus of at least 60 files. Configs and references support it and need no published guide ("no guide" is no reason to keep a default).
- A `keep`/`preserve`/`derive`/`auto`/`consistent` value wins by changing nothing: the explicit values are compared with each other. One that clearly beats the others replaces a preserve default; when they tie, the preserve value stays (`end_of_line: auto`: the sweep corpus is LF by construction, so `lf` winning says nothing; the document markers `document_start`/`document_end` of YAML and GitHub Actions: `never` ties `preserve`, and removing `---` is the author's choice).
- Not style: parse modes (SQL `dialect`). Not changed: a value that changes meaning or that the safety check refuses; an option that is buggy at the new value (named below).
- `line_width` and `max_blank_lines` sweeps are monotone (a larger value keeps more of the source). `line_width` stays 80, with the languages' own 88 (Python), 100 (Java, XML), 120 (C#, PHP, Ruby, Kotlin); `max_blank_lines` stays.
- Languages that mix in one project share one default, decided on their combined evidence (the sum of the sweeps, and the sum with each language weighted equally; both must agree): c and cpp (2 spaces: space2 97,114 vs space4 114,567; `pointer_alignment` left 96,120 vs right 97,114; `indent_case_labels` true 94,790 vs 97,114), yaml and github-actions (`prefer_double` 2,316 vs single 2,625), the html family html, vue, svelte, angular (`bracket_same_line` true 30,501 vs false 30,793, 0.9% (weighted 0.3%); `whitespace_sensitivity` strict 29,925 vs css 30,793, 2.8% (weighted 1.6%): both under 3%, so both keep their defaults).

## Changed defaults
Lines = lines changed on the corpus by the old value, then by the new one (lower is closer to code as written).

| Language | Option | Old | New | Evidence |
|---|---|---|---|---|
| shell | `indent_style`, `indent_size` | tab, 4 | space, 2 | space2 15,536 vs tab 15,874 (joint sweep, 218 files); configs space 11:3, size 2:10; Google guide |
| shell | `indent_case_arms` | false | true | 15,874 to 15,337; Google guide |
| java | `indent_size` | 2 | 4 | 29,978 to 22,719 (420 files); configs 4:13, 2:6 |
| c, cpp | `pointer_alignment` | right | left | combined 97,114 to 96,120; cpp 45,684 to 42,362 (364 files), configs left 11, right 2; Google, Mozilla, WebKit, Chromium |
| c, cpp | `indent_case_labels` | false | true | combined 97,114 to 94,790; Google, Mozilla |
| js | `quote_style` | double | single | 29,276 to 26,451 (488 files); configs single 18, double 5; Airbnb, Standard, Google. Vue, Svelte, Angular scripts and expressions follow |
| kotlin | `line_width` | 140 | 120 | configs 120:6, 100:3, 140:1; the IDE default |
| kotlin | `assignment_layout` | multiline | compact | 10,504 to 8,251 (319 files; fluid 8,254) |
| kotlin | `function_signature_wrap_min_parameters` | 2 | 4 | 10,504 to 10,192 (the largest value swept) |
| dockerfile | `indent_size` | 4 | 2 | 1,790 to 1,730 (109 files); configs 2:9, 4:3 |
| yaml, github-actions | `quote_style` | preserve | prefer_double | yaml double 1,219 vs single 1,808 (247 files), workflows single 817 vs double 1,097, combined 2,316 vs 2,625; Prettier |
| yaml, github-actions | `sequence_indent` | preserve | indented | yaml 3,599 vs flush 4,986; workflows 1,111 vs 13,943; Prettier, yamllint, Kubernetes |
| json, jupyter | `collapse` | preserve | opening_break | 9,853 vs always 13,083, never 13,181 (252 files); the three JSON presets; jupyter has no signal and follows |
| toml | `collapse` | preserve | always | 3,903 vs never 7,036 (184 files); taplo |
| toml | `indent_size` | 2 | 4 | 3,768 to 3,421; configs 4:6, 2:5 |
| csharp | `trailing_commas` | preserve | multiline | 12,304 vs never 12,233 (0.6%, a tie; 400 files); CSharpier, Google, StyleCop presets |
| csharp | `closing_paren_line` | own_line | same_line | 12,205 to 10,880 (400 files) |
| makefile | `spaced_assignments` | all | plain | 475 to 369 (94 files); mbake |
| ini | `space_around_equals` | true | false | 1,059 to 885 (49 files, below 60); git, php.ini write spaces |
| sql | `keyword_case` | consistent | upper | 7,836 vs lower 9,358 (112 files); identifier and type case stay `consistent` (case-sensitive databases) |

## Clear losers kept
| Option | Evidence | Why it stays |
|---|---|---|
| csharp `preserve_single_line_blocks` (false; true wins 12,205 to 11,761, 400 files) | configs true:17 | Buggy at `true`: a one-line block whose content does not fit the width is wrapped inside its braces and the output is not stable ([bugs.md](../bugs.md)). The fix needs a width-aware choice in `format/flat.rs`; the default follows when it is built |
| cpp `derive_pointer_alignment` (false; true wins 8.5%) | configs false:15, true:1 | A heuristic mode that depends on the file; explicit left is the default |
| `end_of_line` (auto, every language) | lf beats crlf by 44-99% | The corpus is LF by construction; `auto` keeps a Windows checkout intact |
| yaml, github-actions `document_start`, `document_end` | never ties preserve | Removing `---` or `...` is the author's choice |
| sql `identifier_case`, `type_case` | lower wins 12.3% and 6.1% | A case change of a name can change meaning on a case-sensitive database |
| sql `dialect` (ansi) | mysql wins 8.3% | A parse mode, not style (mysql also refuses 12 files) |
| hcl `final_newline` (true; false wins 3.4%) | every tool and guide: true | A file ends with a newline |
| css, scss, less `single_quote` (false) | false wins 14.6% (css) | already the winner |
| js `bracket_spacing` (true) | true wins 1% | already the winner |
| html family `bracket_same_line` (false), `whitespace_sensitivity` (css) | combined under 3% (see the rule); html alone wins 3.4% and 5.6% | The four share one value; strict also breaks Angular and Vue interpolations onto lines of their own |
| kotlin `member_chain_style` (wrapped; grouped wins 3.3%) | 10,504 vs 10,153 | `grouped` costs 29% more allocations in the Kotlin format bench (instructions +1.7%): the user keeps `wrapped` |
| `line_width`, `max_blank_lines` (monotone sweeps) | see the rule | Decided with the configs and guides |

## Presets
A preset that relied on an old default sets the value, so its output is the tool's: `shell/shfmt` (tabs, `indent_case_arms: false`), `java/google` (2, already), `cpp/webkit|microsoft|gnu` (`indent_case_labels: false`, `pointer_alignment: right` where the tool's is right), `csharp/csharpier-compat|google` (`closing_paren_line: own_line`), `dockerfile/dockerfmt` (4), `js/biome` (double quotes), `yaml/yamllint` (`quote_style: preserve`), `kotlin/ktlint` (width 140, `function_signature_wrap_min_parameters: 2`, `assignment_layout: multiline`, which the layout rules of the preset read). The parity legs (`tests/parity/*/sudsy.yaml`) that mirror a tool set the same values: `clang-format`, `google-java-format`, `ktlint`, `dotnet-format`, `prettier-js`, `prettier-html`, `prettier-angular` (js quotes), `sqlfluff`, `sqlfluff-fixtures`.
