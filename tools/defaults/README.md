# tools/defaults: evidence for the format defaults

Collects what is popular per language and format option, so the defaults of `sudsy.yaml` can be chosen on data (roadmap: "Default options for every language"). The decisions made from it are in [docs/ai/design/defaults.md](../../docs/ai/design/defaults.md); re-running shows where a default has drifted from the evidence. Everything is data plus four small scripts (Python 3.11+ with PyYAML; `git`; a release `sudsy`).

| File | What |
|---|---|
| `repos.toml` | Per language section of the schema, 8-50 real-world projects pinned by commit (`owner/name@sha`), and how files are picked. |
| `config_map.toml` | Config files of the formatter tools and the table tool key -> Sudsy option (and value). |
| `reference.toml` | The reference tool's default and the published style guides per option. |
| `pin.py`, `fetch.py` | Pin new projects to the HEAD of their default branch; fetch the files of a section (and the tools' config files) into a work area. |
| `sweep.py` | Formats the corpus once per candidate value of every format option. |
| `configs.py` | Counts the explicit values in the projects' tool configs. |
| `summarize.py` | Merges reference and presets, writes the summaries. |
| `data/<section>.json` | Everything per language: `sweep`, `configs`, `reference`, `analysis`. |
| `data/<section>.md` | One table per language: option, default, sweep winner with margin, loss of the default, signal, config counts, reference. |
| `data/cross-language.md` | The shared keys (`indent_size`, `indent_style`, `line_width`, quotes, `semi`, trailing commas, `bracket_spacing`, `final_newline`, `max_blank_lines`) per language, and indentation style and width swept together. |

## Re-run

```
cd tools/defaults
python3 pin.py                    # only after adding projects to repos.toml
python3 fetch.py all              # or one or more sections; work area WORK (lib.py, env DEFAULTS_WORK), about 130 MB
CARGO_TARGET_DIR=<slot> ...       # a release build of the CLI: SUDSY_BIN or <CARGO_TARGET_DIR>/release/sudsy
python3 sweep.py --jobs 3 all     # a section name instead of `all` for one language
python3 configs.py all
python3 summarize.py
```

The work area (clones are deleted at once; the corpus stays for the sweep) can be deleted after a run; the data stays in `data/`. Measured on this 4-core host, release build: fetching all 40 sections (shallow, blobless, 6 projects at a time) takes under 10 minutes, the sweep 3 minutes (941 formatter runs over 7,055 files, 3 sections in parallel; one language is 1-95 s), `configs.py` and `summarize.py` a few seconds.

## How the projects were chosen

By popularity as the author knows it (GitHub stars, registry downloads), per language, before any result was looked at: the large frameworks and libraries, the well-known applications, and the projects whose files are the typical file of a format (the official Dockerfiles, the workflows of the big repositories, the notebooks of the well-known books). A project appears in several sections when it holds several languages. Small formats take fewer projects (Procfile, EditorConfig, INI, `.gitignore`: 20-40, but few files each). Reference tools' own repositories and test suites (Black, ruff, Prettier, RuboCop, ktlint, google-java-format, sqlfluff, the conformance suites) are not used; several names come from `tests/conformance/fetch-*.sh`. A name that does not exist is dropped by `pin.py`.

Per project, `per_repo` files (10 by default) are taken, spread over the tree by a hash of the path, 120 bytes to 60 KB (notebooks 150 KB), no vendored, test, fixture, generated, minified or build paths and no file whose head says generated (`lib.py` `EXCLUDE_RE`). Files the formatter rejects are left out of the sweep and counted (`files_rejected`). The set is therefore a sample of each project's hand-written code, not of the whole project.

## What the sweep measures

For each option of the section (schema `format` options, 534 of 598; array options are not swept), the corpus is formatted once per candidate value with every other option at its default: all enum values, both booleans, `indent_size` 2/4/8, `line_width` 80/100/120, other integers default-1, default, default+1 and twice the default. Per value: files changed, lines changed (per file the larger of the added and deleted lines of `git diff --numstat`), files rejected. A value that crashes or a config error is marked (`cfg_error`) and left out. Indent style and width are also swept together (`joint_indent`), because the width is meaningless under tabs.

Reading it:
- Fewer changed lines means the value is closer to the code as written. The formatter's own gaps (what it changes whatever the value) are a constant offset: `baseline_lines` in the file, so margins are small percentages of a large number. Signal is `none` when the best and the worst value differ by under 0.3% of the worst, `weak` under 3%, else `clear`. `loss` is how many more lines the current default changes than the winner; a clear signal with a loss of 3% or more is marked `<`.
- `keep`-like values (`keep`, `preserve`, `auto`, `inherit`, `no_change`, `leave`, `consistent`) win by changing nothing, so they are left out of the winner; compare the explicit values.
- `line_width` and `max_blank_lines` are monotone: a larger value keeps more of the source, so the sweep leans to the largest candidate. Read them with the config counts and the references, not alone.
- Many projects are not formatted by any tool, so a value can win by being the style that the formatter's other choices already match; and a project formatted by a tool shows that tool's default. The config counts are the check on both.
- Options of one cluster interact (indent style and size are swept together; the others are not). An option that only matters under another (`bracket_same_line` in files without JSX) shows no signal.
- Small corpora (under 60 files: less, graphql, mako, procfile, ini, editorconfig) are marked in their summary.

## Configs

`fetch.py` also takes the tools' config files of every project (names in `config_map.toml`, depth 2 at most). `configs.py` reads them by format (`.editorconfig`, JSON/JSONC, YAML, TOML, ini, and regex for `prettier.config.js` and PHP-CS-Fixer), maps each explicit key through the table to a Sudsy option and value, and counts projects per value (`tools`: which tool). `.editorconfig` sections count for a language when their glob covers one of its files; `editorconfig[*]` is a catch-all header (`[*]`), `editorconfig` a header that names the language. Values that map to nothing are listed under `unmapped` (a clang-format `ColumnLimit: 0`, `indent_size = tab`). Tools in the table: EditorConfig (shared keys, shfmt, ktlint, dotnet), Prettier, Biome, Deno, Black, ruff, flake8, clang-format, RuboCop, PHP-CS-Fixer, CSharpier, yamllint, markdownlint, sqlfluff, taplo. rustfmt is not in the list: Sudsy has no Rust language.

## Limits

- C# needs the worker: `SUDSY_CSHARP_WORKER=<Sudsy.Worker.dll> python3 sweep.py csharp` (a published worker, .NET 10). Options whose every run failed (`accessor_blank_lines`, `member_attribute_line`, ... under a `preserve` default) have no sweep numbers.
- One sample of 1-50 projects per language, chosen by the author; the options of the layout algorithms (member chains, hugging, assignment layouts) have no published reference and no config key, so only the sweep speaks for them, and it speaks about what the corpus's formatter-free code looks like, which is weak evidence for a layout.
- Reference values are written from the tools' and guides' documentation by hand; a source that has no rule for an option is absent. Presets (`crates/lang-*/presets`) are added as `preset:` sources automatically.
- The corpus is the HEAD of the default branch at pin time; `repos.toml` commits make a re-run reproducible.
- Found on the way, in `docs/ai/bugs.md`: Python `member_chain_style: grouped` overflows the stack.
