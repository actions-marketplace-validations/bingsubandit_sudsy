# agent-bench: the agent benchmark

Two layers on committed scenario repositories (`scenarios/py`, `ts`, `multi`) with seeded damage, native
tools against Sudsy on matched rule sets. The deterministic layer (`static.py`) prints what each stack
outputs and needs, with no agent and no cost; the agent layer runs headless Claude Code on the same
scenarios. Method, classes, fairness rules and batch sizes:
[docs/ai/design/agent-integration.md](../../docs/ai/design/agent-integration.md#step-1-the-agent-benchmark).
Deterministic numbers: [docs/ai/performance/agent-numbers.md](../../docs/ai/performance/agent-numbers.md).
`tasks/sanity/` is a small set of real-repository tasks (click, humanize, ufo, pathe) that checks the
scenario results against real code; it is never quoted.

Needs `git`, `uv`, `node`/`npx` and a release build of Sudsy (`CARGO_TARGET_DIR=<slot> cargo build --release -p cli`;
`--sudsy PATH` for another); the agent layer also needs `claude` (logged in) and costs money (smoke on Haiku
about $2, full on Sonnet about $14, see `--dry-run`).

```bash
scripts/agent-bench.sh --static --sudsy PATH [--write]       # deterministic layer; --write regenerates agent-numbers.md
python3 tools/agent-bench/fetch.py                           # clones and tool environments into cache/ (also run by the others)
python3 tools/agent-bench/validate.py --sudsy PATH [--version sanity]  # every task, per arm: fails untouched, reference passes, base clean
python3 tools/agent-bench/test_bench.py                      # checks of the harness itself
python3 tools/agent-bench/matched.py --sudsy PATH [--scenarios]  # regenerate the matched Sudsy configs (configs/, scenarios/*/sudsy/sudsy.yaml)
scripts/agent-bench.sh --smoke --dry-run                     # the plan, the cost estimate and the instruction blocks
scripts/agent-bench.sh --smoke [--pairs E1,E3,B] [--task-set sanity]  # a smoke batch -> data/<date>-<sha>-smoke.jsonl
python3 tools/agent-bench/stats.py data/BATCH.jsonl          # per pair: ratios, success, mistakes, size estimate
python3 tools/agent-bench/stats.py --compare A.jsonl B.jsonl # repeatability of two batches
python3 tools/agent-bench/transcripts.py data/BATCH.jsonl    # where the turns of each run go (tool calls, hook answers)
```

- `pairs.toml`: the comparisons (B and B-hooks are the published ones; E* are internal evidence on the same
  scenarios); `arms.toml`: what each arm changes (commands, hooks, shim, config); `repos.toml`: the sanity
  repositories and the scenario stacks (`scn-*`), pins, tool versions, each family's commands;
  `bench.lock.toml`: task set, Claude Code version, models, reps, limits, the tokenizer.
- `scenarios/<stack>/`: `tree/` (the clean project), `native/` (the tools' config files), `sudsy/` (generated
  `sudsy.yaml` and the project's rules), `sudsy.extra.yaml` (what the generator adds).
- `tasks/<set>/<id>/task.toml`: `repo` (a scenario stack), `kind` (the class), `pairs`, `text`, `rationale`,
  `tests`, `scope`, `feedback` (the edit the deterministic layer's hook round makes), seeded damage
  (`seed_ops`, `seed_edits`), the reference (`solution_edits`, `solution_cmds[_<family>]`), `clean`,
  `clean_rules[_<family>]`, `formatted`, `checks`, `claude_md` (the project policy), `violation_edits` (the
  policy shortcut every arm must flag), `legacy` (the unseeded tree has findings), and `hidden/` and `tree/`
  folders (hidden tests, extra start files). Real-repository tasks add `commit` + `hidden`.
- `setup_run.py`, `arms.py` (instruction template `instructions.md`, allowlist, hooks), `hook.py` (the native
  hook arms; the sudsy ones run `sudsy hook`), `wrap.py` (the `sudsy` of the shim arms), `verify.py`, `bench.py`
  (plan, run, record), `stats.py`, `static.py`.
- Run directories and transcripts: `<slot>/agent-bench/` (`AGENT_BENCH_WORK`), never inside a checkout.
