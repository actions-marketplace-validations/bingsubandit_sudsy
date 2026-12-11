#!/usr/bin/env bash
# Sourced by fetch-<lang>-corpus.sh. `fetch_tarballs <lang>` reads `repo sha tar-pattern...` lines
# from stdin (TARBALL_OWNER=1: folders named <owner>__<repo>, for corpora whose repositories share names) and extracts the matching files of each pinned GitHub tarball into
# tests/conformance/corpus/<lang>/<repo> (gitignored).
set -euo pipefail
set -f  # the tar patterns are not for the shell

# `curl_retry URL FILE`: download with up to 6 tries on 429, 5xx and network errors (curl's backoff: 1 s, doubling;
# CURL_RETRY_DELAY fixes the delay). GITHUB_TOKEN, when set, raises GitHub's rate limit.
curl_retry() {
  local opts=(-sSfL --retry 6 --retry-all-errors)
  [ -z "${CURL_RETRY_DELAY:-}" ] || opts+=(--retry-delay "$CURL_RETRY_DELAY")
  [ -z "${GITHUB_TOKEN:-}" ] || opts+=(-H "Authorization: Bearer $GITHUB_TOKEN")
  curl "${opts[@]}" -o "$2" "$1"
}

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
    # (the download is retried with backoff on 429 and 5xx; GITHUB_TOKEN, when set, raises GitHub's rate limit)
    if ! curl_retry "https://codeload.github.com/$repo/tar.gz/$sha" "$out.tmp.tgz" ||
      ! tar -xzf "$out.tmp.tgz" -C "$out.tmp" --strip-components=1 "${args[@]}"; then
      [ -n "${TARBALL_LENIENT:-}" ] && [ -n "$(ls -A "$out.tmp")" ] || {
        rm -rf "$out.tmp" "$out.tmp.tgz"
        echo "fetch of $repo failed" >&2
        return 1
      }
    fi
    rm -f "$out.tmp.tgz"
    mv "$out.tmp" "$out"
  done
  echo "corpus ready: $dest"
}
