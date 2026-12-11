#!/usr/bin/env bash
# Generates the license notices of the release: THIRD-PARTY-LICENSES.md (every crates.io
# dependency linked into the binaries: cargo-about with about.toml and about.hbs) and
# editors/vscode/THIRD-PARTY-LICENSES-NODE.md (the npm packages the extension bundles; needs
# `npm ci` in editors/vscode). Both are build outputs, not committed; the release workflow
# calls this once and every archive and .vsix ships them. Needs cargo-about 0.9.3, installed
# with --locked --features cli.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo about generate --locked -c about.toml about.hbs -o THIRD-PARTY-LICENSES.md
(cd editors/vscode && node scripts/npm-licenses.mjs)
ls -l THIRD-PARTY-LICENSES.md editors/vscode/THIRD-PARTY-LICENSES-NODE.md
