#!/usr/bin/env bash
# Sourced by fetch-<lang>-corpus.sh. `fetch_tarballs <lang>` reads `repo sha tar-pattern...` lines
# from stdin (TARBALL_OWNER=1: folders named <owner>__<repo>, for corpora whose repositories share names) and extracts the matching files of each pinned GitHub tarball into
# tests/conformance/corpus/<lang>/<repo> (gitignored).
set -euo pipefail
set -f  # the tar patterns are not for the shell

fetch_tarballs() {
  local dest repo sha patterns out p args
  dest="$(cd "$(dirname "${BASH_SOURCE[1]}")" && pwd)/corpus/$1"
  mkdir -p "$dest"
  while read -r repo sha patterns; do
    out="$dest/${TARBALL_OWNER:+${repo%%/*}__}${repo#*/}"
    [ -d "$out" ] && continue
    rm -rf "$out.tmp"
    mkdir -p "$out.tmp"
    args=()
    for p in $patterns; do case "$p" in "!"*) args+=("--exclude=${p#!}") ;; *) args+=(--wildcards "$p") ;; esac; done
    # TARBALL_LENIENT=1: a pattern that matches nothing in a repository is not an error (a repository with no file at all is)
    # (an `if`, not `|| { ...; }`: set -e does not stop a failing group at the end of an || list, and the empty folder
    # would stay behind as a finished fetch)
    if ! curl -sSfL "https://codeload.github.com/$repo/tar.gz/$sha" | tar -xz -C "$out.tmp" --strip-components=1 "${args[@]}"; then
      [ -n "${TARBALL_LENIENT:-}" ] && [ -n "$(ls -A "$out.tmp")" ] || {
        rm -rf "$out.tmp"
        echo "fetch of $repo failed" >&2
        return 1
      }
    fi
    mv "$out.tmp" "$out"
  done
  echo "corpus ready: $dest"
}
