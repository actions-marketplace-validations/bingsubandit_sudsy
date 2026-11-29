#!/usr/bin/env bash
# The repo checks itself: `sudsy check` (format --check and lint) of this repository, with a debug
# build of this commit and the settings of sudsy.yaml; a warning fails it like an error.
# Usage: scripts/self-check.sh [fix|time]   (SELF_CHECK_FORMAT=github: annotations, as in CI)
# `fix` first runs `sudsy fix` (the safe fixes, then the formatter); `time` prints the wall time of
# three runs of `sudsy check` (docs/ai/performance/numbers.md).
set -euo pipefail
cd "$(dirname "$0")/.." || exit 1
. scripts/lib/slot.sh
cargo build -q -p cli
# C# files are parsed by the worker: SUDSY_CSHARP_WORKER names the debug build of this commit.
dotnet build -v q --nologo workers/csharp/Sudsy.Worker >/dev/null
SUDSY_CSHARP_WORKER=$PWD/workers/csharp/Sudsy.Worker/bin/Debug/net10.0/Sudsy.Worker.dll
export SUDSY_CSHARP_WORKER
bin=${CARGO_TARGET_DIR:-target}/debug/sudsy
if [ "${1:-}" = time ]; then
  TIMEFORMAT='sudsy check: %R s'
  for _ in 1 2 3; do time "$bin" check >/dev/null 2>&1; done
  exit 0
fi
[ "${1:-}" != fix ] || "$bin" fix --format concise || true
log=.cargo/tmp/self-check.log
"$bin" check --format "${SELF_CHECK_FORMAT:-concise}" 2>&1 | tee "$log"
grep -q ' 0 warning(s)$' "$log" || {
  echo "self-check: warnings left: fix them (scripts/self-check.sh fix), or set the rule off in sudsy.yaml with a reason" >&2
  exit 1
}
