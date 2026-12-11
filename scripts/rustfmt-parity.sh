#!/usr/bin/env bash
# rustfmt for the parity runner (`scripts/parity.sh format rustfmt`): formats FILE with the edition of its style (`edition2021`
# or `edition2024`, from the `edition` of the file's Cargo.toml: `style_by_manifest` in scripts/parity_tools.json). A file that
# does not parse as 2021 (let chains need 2024) is tried as 2024: the single files of the corpus carry no Cargo.toml.
# rustfmt is the 1.99.0 of rust-toolchain.toml (the runner works outside the repository, where rustup has no default).
# Prints the formatted text; exit 1 when no edition parses.
set -u
export RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-1.99.0}"
case "${2:-edition2021}" in
  edition2024) editions="2024" ;;
  *) editions="2021 2024" ;;
esac
for e in $editions; do
  rustfmt --edition "$e" --emit stdout <"$1" 2>/dev/null && exit 0
done
exit 1
