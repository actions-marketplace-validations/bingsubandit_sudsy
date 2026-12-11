#!/usr/bin/env bash
# One leg of .github/workflows/nightly.yml: `scripts/ci-nightly-run.sh <leg name> <script> [args]`.
# Runs the script; a failure whose log shows a rate limit or a network error and no parity verdict is
# infrastructure: retried with backoff (NIGHTLY_BACKOFF seconds, default "60 240"), then reported as a
# warning annotation `infra: <leg>` (exit 0, so it is no drop). Any other failure is a drop: exit 1, the
# job summary lists leg, ratchet lines (measured vs ratchet) and the first lines of the failure, and an
# error annotation `drop: <leg>` carries them for scripts/nightly-parity-report.sh.
set -uo pipefail
leg=$1
shift
log=${NIGHTLY_LOG:-$(mktemp)}
infra='429|Too Many Requests|rate limit|Could not resolve host|Connection (reset|timed out)|timed out|TLS|HTTP (5[0-9][0-9])|returned error: (5[0-9][0-9])|ECONNRESET|ETIMEDOUT|EAI_AGAIN'
verdict='ratchet|DIFFERENT|MISMATCH|changes on a second format|refused by the safety|^MISS |only sudsy|unclassified|test .* FAILED|panicked at'
summary=${GITHUB_STEP_SUMMARY:-/dev/null}
backoffs=(0 ${NIGHTLY_BACKOFF:-60 240})
rc=0
for wait in "${backoffs[@]}"; do
  [ "$wait" -eq 0 ] || {
    echo "retry in ${wait}s (infrastructure error)"
    sleep "$wait"
  }
  "$@" 2>&1 | tee "$log"
  rc=${PIPESTATUS[0]}
  [ "$rc" -ne 0 ] || exit 0
  # a parity verdict or a compile error is a result, not a network problem
  if grep -qE "$verdict|^error(\[|:)" "$log" || ! grep -qE "$infra" "$log"; then break; fi
done
# annotation text: workflow commands carry newlines as %0A
esc() { sed -E 's/%/%25/g; s/\r//g' | awk '{ printf "%s%%0A", $0 }'; }
clean=$(sed -E 's/\x1b\[[0-9;]*m//g' "$log")
if ! grep -qE "$verdict|^error(\[|:)" "$log" && grep -qE "$infra" "$log"; then
  first=$(printf '%s\n' "$clean" | grep -E "$infra" | head -n 3)
  echo "::warning title=infra: $leg::exit $rc after retries, not a drop%0A$(printf '%s\n' "$first" | esc)"
  {
    echo "### infra: $leg"
    echo "Exit $rc after retries; network or rate-limit error, not a ratchet drop."
    printf '```\n%s\n```\n' "$first"
  } >>"$summary"
  exit 0
fi
ratchets=$(printf '%s\n' "$clean" | grep -E "ratchet|target |mismatch\(es\)" | head -n 10)
firstlines=$(printf '%s\n' "$clean" | grep -E "$verdict|^error" | grep -vE "^ratchet" | head -n 8)
[ -n "$firstlines" ] || firstlines=$(printf '%s\n' "$clean" | tail -n 8)
echo "::error title=drop: $leg::exit $rc%0A$(printf '%s\n%s\n' "$ratchets" "$firstlines" | esc)"
{
  echo "### drop: $leg"
  echo "Exit $rc. Measured vs ratchet:"
  printf '```\n%s\n```\nFirst lines of the failure:\n```\n%s\n```\n' "${ratchets:-(no ratchet line)}" "$firstlines"
} >>"$summary"
exit 1
