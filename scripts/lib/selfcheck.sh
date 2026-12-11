# Sourced by gate.sh and finish.sh. The repo checks itself with the release CI uses (ci.yml, job self-check):
# one pinned command line for the gate step and for finish's check before it dispatches.
SUDSY_SELF_CHECK=(npx --yes @sudsylint/sudsy@0.0.4)
# `sudsy_check [args]`: `sudsy check` with the pinned release on the whole tree (2-3 s).
sudsy_check() { "${SUDSY_SELF_CHECK[@]}" check "$@"; }
# `sudsy_fix_cmd`: the command that formats what `sudsy_check` rejects.
sudsy_fix_cmd() { echo "${SUDSY_SELF_CHECK[*]} format"; }
# `"${NO_WORKER[@]}" CMD...`: CMD without SUDSY_CSHARP_WORKER, as in CI (no prebuilt .NET worker there): a test that needs it
# builds it (lang_csharp::testing::built_worker) or fails here as it does there.
NO_WORKER=(env -u SUDSY_CSHARP_WORKER)
