#!/usr/bin/env bash
# Test of scripts/lib/selfcheck.sh: NO_WORKER drops SUDSY_CSHARP_WORKER, sudsy_check fails when the tool does,
# and gate.sh and finish.sh use both.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/lib/selfcheck.sh
got=$(SUDSY_CSHARP_WORKER=/x "${NO_WORKER[@]}" bash -c 'echo "${SUDSY_CSHARP_WORKER-unset}"')
[ "$got" = unset ] || {
  echo "FAIL: NO_WORKER kept SUDSY_CSHARP_WORKER" >&2
  exit 1
}
SUDSY_SELF_CHECK=(false)
if sudsy_check >/dev/null 2>&1; then
  echo "FAIL: sudsy_check passed a failing tool" >&2
  exit 1
fi
grep -q 'NO_WORKER\[@\]}" cargo nextest' scripts/gate.sh && grep -q 'NO_WORKER\[@\]}" cargo test' scripts/gate.sh || {
  echo "FAIL: gate.sh runs tests with the worker variable" >&2
  exit 1
}
grep -q 'sudsy_check' scripts/gate.sh && grep -q 'sudsy_check' scripts/finish.sh || {
  echo "FAIL: gate.sh or finish.sh does not run sudsy_check" >&2
  exit 1
}
echo "selfcheck tests passed"
