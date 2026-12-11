#!/usr/bin/env bash
# Local targeted bench: the instruction and allocation counts of scripts/bench.sh (callgrind, deterministic) for the
# named bench/inputs folders only, working tree against the merge-base, nothing recorded. Iterate with it on a
# single-language change before the finish run; finish stays the gate.
#   scripts/minibench.sh --lang FOLDER... [--phase parse|format|format-query|lint|...] [--base REV]
# Baseline counts are cached per language and base commit (bench.sh's cache next to the slots), so a repeated run
# measures only the working tree. Rows are bench.sh's metric names (<folder>.<phase>.instr|allocs); --phase keeps the
# rows of those phases. A `<folder>.<phase>.total` row adds instr and alloc-instr: on a host where bench.sh's alloc-instr
# split double counts nested allocator frames, instr comes out negative, so read `total` there. Exit status as bench.sh's.
set -euo pipefail
cd "$(dirname "$0")/.."
args=() phases=()
usage() {
  sed -n '2,9p' "$0" >&2
  exit 2
}
while [ $# -gt 0 ]; do
  case "$1" in
    --lang | --base)
      args+=("$1" "$2")
      shift
      ;;
    --phase)
      phases+=("$2")
      shift
      ;;
    *) usage ;;
  esac
  shift
done
case " ${args[*]:-} " in *" --lang "*) ;; *) usage ;; esac
re=$(IFS='|' && echo "${phases[*]:-}")
status=0
out=$(scripts/bench.sh --no-record "${args[@]}") || status=$?
out=$(awk '$1 ~ /\.(instr|alloc-instr)$/ { m = $1; sub(/\.[a-z-]+$/, "", m); b[m] += $2; c[m] += $3; if (!(m in seen)) { seen[m] = 1; order[++n] = m } }
  { print } END { for (i = 1; i <= n; i++) { m = order[i]; printf "%-26s %14d %14d %+7.2f%%\n", m ".total", b[m], c[m], b[m] ? 100 * (c[m] - b[m]) / b[m] : 0 } }' <<<"$out")
if [ -n "$re" ]; then
  awk -v re="\\\\.($re)\\\\.(instr|allocs|alloc-instr|total)$" '$1 ~ /^[a-z0-9.-]+\.[a-z-]+\.[a-z-]+$/ { if ($1 ~ re) print; next } { print }' <<<"$out"
else
  echo "$out"
fi
exit "$status"
