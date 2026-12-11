# Interactive `sudsy init`

In a terminal `sudsy init` asks instead of writing an empty config; migration (`--from`), presets and the agent files are also flags. Detail and tests: [config/cli.md](../config/cli.md#init-questions).

## Flow

Every question has a default taken from the repository, so pressing Enter through all of them gives a sensible config. Ctrl-C or Esc at any point writes nothing.

1. **Scan.** The working directory is scanned (the CLI's own file walk, capped in time and files); one line lists the languages found with file counts. Every language found is set up: no question, no flag.
2. **Style and lint, only when another tool's config was found** (Prettier, ESLint, Biome, stylelint, yamllint, StyleCop, CSharpier, HTML tools; JavaScript configs are read by running the installed tool, with consent, step 3):
   - Style: keep your tools' settings (default; the hint names the tools and languages) or Sudsy's defaults. Two tools standing for different styles of one language are asked about, and a value two tools set differently; nothing is dropped silently.
   - Lint: Sudsy's default set (default), or add the rule sets (presets and rule levels) of the tools that have any. A rule set the kept style already extends is not offered again.
   - Nothing found: neither question; the config holds Sudsy's default style and rule set. `--preset` picks a preset instead.
3. **JavaScript configs.** A config that is JavaScript is resolved by the tool installed in the repository (`node_modules/.bin/<tool>`), after asking; `--run-tools` answers for scripts. Without a terminal and without the flag nothing is run.
4. **AI agents:** one question, `Set up AI agents?`, whose option lists what it writes: the agent skill (folders in config/cli.md), the MCP server and the Claude Code hooks. Default yes when `.claude/` exists. Nothing is written to `AGENTS.md` or `CLAUDE.md`.
5. **Editor and CI:** recommend the VS Code extension in `.vscode/extensions.json` and format on save; write a GitHub Actions job. Each off by default, shown only when the folder exists or the repository is on GitHub; an existing file is merged or left alone, never overwritten.
6. **Summary:** the files to be written and the config text, then confirm. Afterwards the next command (`sudsy check`) and, for a migration, the report of what did not map.

## Rules

- **Never blocks a script.** Questions only when stdin and stderr are terminals and no CI variable is set. Without a terminal, `init` does what it does today. Every question has a flag (`--preset`, `--from` repeatable, `--agents`, `--run-tools`, `--vscode`, `--ci`), `--yes` takes all defaults (it never runs a tool), and any given flag answers its question.
- **One model.** Questions and flags fill the same answers struct; one function turns answers into files. The questions hold no logic of their own, so tests run on the struct, and the prompts are tested with scripted input.
- Data decides: languages, presets, descriptions and tool config files come from the registries; no language names in the init code beyond the migrators.
- An option's description is dimmed after a ` · ` separator, so it reads apart from the label with and without colour.
- Accessible: works without colour, with `NO_COLOR`, in a narrow terminal and on Windows.

## Library measured

Release, stripped, one prompt each of multi-select, select and confirm, over a hello-world of 332,520 bytes: `dialoguer` 0.12 without default features +65 KB and 5 crates (`console`, `libc`, `shell-words`, `unicode-width`); `inquire` +266 KB, 37 crates; `cliclack` +197 KB, 58 crates. An own module needs `console` for raw mode anyway (`unsafe` is forbidden). `dialoguer` is used; `ctrlc` (+0.1 KB, 6 crates with `nix`) restores the cursor on Ctrl-C.

## Done when

A new user in a mixed repository gets a working `sudsy.yaml` without reading a flag list; `sudsy check` runs on the result without config errors for every combination the tests cover; docs (`docs/configuration.md`, `docs/ai/config/cli.md`, README if it names init, the site's Getting started with a terminal recording as text) are updated.
