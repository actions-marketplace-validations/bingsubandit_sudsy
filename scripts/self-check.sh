#!/usr/bin/env bash
# The repo checks itself: `sudsy check` (format --check and lint) of this repository with the settings
# of sudsy.yaml, run by a pinned Sudsy release from npm, as any project using Sudsy runs it (not a
# build of this commit: a formatter change does not reformat the repo until the next release is pinned).
# A warning fails it like an error.
# Usage: scripts/self-check.sh [fix|time]   (SELF_CHECK_FORMAT=github: annotations, as in CI)
# `fix` first runs `sudsy fix` (the safe fixes, then the formatter); `time` prints the wall time of
# three runs of `sudsy check` (docs/ai/performance/numbers.md).
set -euo pipefail
cd "$(dirname "$0")/.." || exit 1
# The release the repo is checked with; bumped after each release (docs/ai/development/ci-release.md).
version=0.0.4
dir=.cargo/tmp/sudsy-$version
bin=$dir/node_modules/.bin/sudsy
# The npm package carries the binary and the C# worker; C# needs a .NET runtime (10 or later).
[ -x "$bin" ] || npm install --prefix "$dir" --no-audit --no-fund --silent "@sudsylint/sudsy@$version"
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
