#!/usr/bin/env bash
# The latest nightly run (.github/workflows/nightly.yml) in a few lines: state, legs that dropped
# (leg, measured vs ratchet from the job annotation) and legs that hit infrastructure errors.
# `gh api` REST only. Usage: scripts/nightly-parity-report.sh [run id]
set -euo pipefail
repo=${GITHUB_REPOSITORY:-$(git config --get remote.origin.url | sed -E 's#.*github.com[:/]##; s#\.git$##')}
wf=nightly.yml
run=${1:-$(gh api "repos/$repo/actions/workflows/$wf/runs?per_page=1" --jq '.workflow_runs[0].id')}
gh api "repos/$repo/actions/runs/$run" --jq '"nightly run \(.id) (\(.event), \(.created_at)): \(.status) \(.conclusion // "-") \(.html_url)"'
suite=$(gh api "repos/$repo/actions/runs/$run" --jq .check_suite_id)
runs=$(gh api --paginate "repos/$repo/check-suites/$suite/check-runs?per_page=100" --jq '.check_runs[]|[.id,.name,.conclusion // .status,.output.annotations_count]|@tsv')
total=$(printf '%s\n' "$runs" | grep -c . || true)
ok=$(printf '%s\n' "$runs" | awk -F'\t' '$3=="success"' | grep -c . || true)
echo "legs: $ok of $total green"
# only legs with annotations are read: failed ones carry `drop:`, green ones may carry `infra:`; others still running are named
printf '%s\n' "$runs" | while IFS=$'\t' read -r id name state notes; do
  [ -n "$id" ] || continue
  case "$state" in
    success | failure | cancelled | timed_out)
      [ "${notes:-0}" -gt 0 ] || {
        [ "$state" = success ] || echo "$name: $state"
        continue
      }
      gh api "repos/$repo/check-runs/$id/annotations" --jq '.[]|select(.title|test("^(drop|infra): "))|"\(.title)\n\(.message|split("\n")|map(select(length>0))|.[0:4]|map("  "+.)|join("\n"))"'
      ;;
    *) echo "$name: $state" ;;
  esac
done
