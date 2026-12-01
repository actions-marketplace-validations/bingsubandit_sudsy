#!/usr/bin/env bash
# rustfmt for the parity runner (`scripts/parity.sh format rustfmt`): formats FILE as edition 2021 and, when that does not
# parse (let chains need 2024), as edition 2024 (the corpus copies carry no Cargo.toml, so the edition is not known).
# rustfmt is the 1.99.0 of rust-toolchain.toml (the runner works outside the repository, where rustup has no default). Prints the formatted text; exit 1 when neither edition parses.
set -u
export RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-1.99.0}"
rustfmt --edition 2021 --emit stdout <"$1" 2>/dev/null && exit 0
rustfmt --edition 2024 --emit stdout <"$1" 2>/dev/null && exit 0
exit 1
