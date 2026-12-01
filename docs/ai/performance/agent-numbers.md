# Agent benchmark: deterministic numbers

What each stack prints and needs on fixed scenarios, with no agent in the loop ([design](../design/agent-integration.md#step-1-the-agent-benchmark)). Latest values only; `scripts/agent-bench.sh --static --write` regenerates this file, and a second run on the same versions prints the same numbers.

- Sudsy: sudsy 0.0.4, `crates/` tree 102dfa925c (release build).
- Native tools: hadolint-py 2.15.1.3, ruff 0.15.9, shellcheck-py 0.11.0.1, shfmt-py 4.2.0, yamllint 1.38.0, eslint 9.39.5, prettier 3.10.1, typescript-eslint 8.74.0.
- Tokenizer: `o200k_base` of tiktoken==0.14.0, a stand-in (Claude's own is not public); only ratios and trends are meant.
- Machine: aarch64 Linux, Python 3.13.18; the counts do not depend on it.

- _report_: tokens of the output of the stack's check commands on the start tree (native: concise modes where the tool has one) and the findings in it (lint findings plus unformatted files).
- _commands_: the check commands, the fix commands the stack documents, and the check again (the fix commands: native ruff `--fix` and `format`, ESLint `--fix` and Prettier, `shfmt -w`; Sudsy `fix`).
- _fixed_: findings gone after the safe fix commands / after the unsafe ones too (native: ruff `--unsafe-fixes`; ESLint has no unsafe fixes); _left_: findings an edit has to remove.
- _feedback_: tokens the post-edit hook shows after an edit that adds one finding to a file with old findings (native: every finding of the file; Sudsy: only the new one).
- Ratios are Sudsy / native; below 1.00 means Sudsy prints less.

| Scenario            | Class          | report tokens (native / Sudsy) | findings  | commands | fixed safe / unsafe | left    | feedback tokens |
| ------------------- | -------------- | ------------------------------ | --------- | -------- | ------------------- | ------- | --------------- |
| multi-config-change | multi-language | 9 / 16 (1.78)                  | 0 / 0     | 6 / 1    | 0 / 0 vs 0 / 0      | 0 / 0   | 48 / 54 (1.12)  |
| multi-lint-debt     | multi-language | 264 / 230 (0.87)               | 9 / 7     | 15 / 3   | 2 / 2 vs 3 / 3      | 7 / 4   | 48 / 54 (1.12)  |
| py-control          | control        | 84 / 89 (1.06)                 | 2 / 2     | 6 / 3    | 1 / 2 vs 0 / 0      | 0 / 2   | 103 / 55 (0.53) |
| py-format-damage    | format-damage  | 102 / 254 (2.49)               | 9 / 9     | 6 / 3    | 9 / 9 vs 9 / 9      | 0 / 0   | 50 / 56 (1.12)  |
| py-lint-debt        | lint-debt      | 173 / 270 (1.56)               | 6 / 6     | 6 / 3    | 2 / 6 vs 1 / 1      | 0 / 5   | 74 / 56 (0.76)  |
| py-long-report      | long-report    | 5208 / 196 (0.04)              | 204 / 204 | 6 / 3    | 60 / 204 vs 0 / 0   | 0 / 204 | 929 / 58 (0.06) |
| py-new-only         | new-only       | 132 / 167 (1.27)               | 4 / 4     | 6 / 3    | 2 / 4 vs 0 / 0      | 0 / 4   | 152 / 56 (0.37) |
| py-policy           | policy         | 9 / 47 (5.22)                  | 0 / 0     | 2 / 1    | 0 / 0 vs 0 / 0      | 0 / 0   | 49 / 55 (1.12)  |
| ts-control          | control        | 101 / 99 (0.98)                | 2 / 2     | 6 / 3    | 1 / 1 vs 0 / 0      | 1 / 2   | 141 / 58 (0.41) |
| ts-format-damage    | format-damage  | 97 / 250 (2.58)                | 9 / 9     | 6 / 3    | 9 / 9 vs 9 / 9      | 0 / 0   | 92 / 59 (0.64)  |
| ts-lint-debt        | lint-debt      | 174 / 235 (1.35)               | 5 / 5     | 6 / 3    | 3 / 3 vs 0 / 0      | 2 / 5   | 116 / 59 (0.51) |
| ts-long-report      | long-report    | 3837 / 98 (0.03)               | 144 / 144 | 6 / 3    | 144 / 144 vs 0 / 0  | 0 / 144 | 718 / 60 (0.08) |
| ts-new-only         | new-only       | 137 / 182 (1.33)               | 4 / 4     | 6 / 3    | 2 / 2 vs 0 / 0      | 2 / 4   | 177 / 59 (0.33) |
| ts-policy           | policy         | 13 / 47 (3.62)                 | 0 / 0     | 2 / 1    | 0 / 0 vs 0 / 0      | 0 / 0   | 91 / 58 (0.64)  |

Per class (sum over the class's scenarios, Sudsy / native):

| Class          | scenarios | report tokens | commands | feedback tokens |
| -------------- | --------- | ------------- | -------- | --------------- |
| multi-language | 2         | 0.90          | 0.19     | 1.12            |
| control        | 2         | 1.02          | 0.50     | 0.46            |
| format-damage  | 2         | 2.53          | 0.50     | 0.81            |
| lint-debt      | 2         | 1.46          | 0.50     | 0.61            |
| long-report    | 2         | 0.03          | 0.50     | 0.07            |
| new-only       | 2         | 1.30          | 0.50     | 0.35            |
| policy         | 2         | 4.27          | 0.50     | 0.81            |

Reading the numbers (all printed by the script's own rows, none tuned):

- Short reports: Sudsy prints more than the native concise modes (format-damage, lint-debt, new-only, a clean tree), because it names the source line and the fix under each finding.
- Long reports and feedback: Sudsy collapses a long report by rule and shows the hook only the new finding; the native tools list every finding of the file (long-report: 20-40x fewer tokens).
- Fixes: Sudsy's JavaScript and TypeScript lint rules have no fixes and its Python lint has few, so `fixed` is lower than the native tools' on lint debt (`left` is what the agent edits by hand); formatting damage is fixed completely on both sides.
- Commands: native counts one fix command per tool (ruff `--fix`, ruff format, ESLint, Prettier, shfmt); Sudsy has one `fix` and one `format`-in-`fix` command.
