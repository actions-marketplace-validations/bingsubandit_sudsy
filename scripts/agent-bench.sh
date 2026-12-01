#!/usr/bin/env bash
# The agent benchmark (docs/ai/design/agent-integration.md, step 1).
#   scripts/agent-bench.sh --static --sudsy PATH [--write] [TASK...]   deterministic layer: no agent, no cost;
#                                                                       --write regenerates docs/ai/performance/agent-numbers.md
#   scripts/agent-bench.sh [--smoke | --full] [--dry-run] [...]        agent layer: headless Claude Code on the
#                                                                       scenarios under paired arms; costs money, needs a
#                                                                       logged-in `claude`; not in CI
#   python3 tools/agent-bench/stats.py tools/agent-bench/data/<batch>.jsonl
# Every option: scripts/agent-bench.sh --help. Task checks without a subject: tools/agent-bench/validate.py.
set -euo pipefail
dir="$(cd "$(dirname "$0")/.." && pwd)/tools/agent-bench"
if [ "${1:-}" = "--static" ]; then
  shift
  exec python3 "$dir/static.py" "$@"
fi
exec python3 "$dir/bench.py" "$@"
