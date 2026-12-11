# Release checklist

State of what a release needs beyond the code. `done` is a file in the repository; `open` names what decides it. The mechanics of a release are in [ci-release.md](ci-release.md).

## Version and changelog

- done: `Cargo.toml`, `editors/vscode/package.json` and its lock agree (0.0.4); `scripts/check-version.sh vX.Y.Z` also needs a `## [X.Y.Z]` section in `CHANGELOG.md`.
- done: `CHANGELOG.md` has the entry of everything since 0.0.4 under `[Unreleased]`.
- open: the version number of the next release and renaming `[Unreleased]` to `[X.Y.Z] - date` (the release workflow takes the notes from that section). Decides: the owner.
- open: the docs use `v0.1.0` as the example tag (`docs/editors-and-ci.md` pre-commit `rev`, action `version` comment). Decides: the number above.

## Channels (all from `release.yml`, one input each)

- done: build targets linux x64/arm64, macOS x64/arm64, Windows x64/arm64; every archive, npm package, wheel and `.vsix` holds the C# worker (`scripts/package-cli.sh`, `scripts/package-channels.py`, `editors/vscode` `stage-server`).
- done: `scripts/package-dry-run.sh <tag>` renders npm, PyPI, Homebrew, Scoop and winget from a published release into a temp dir and checks it; it passes on v0.0.4. Names, versions and descriptions come from `packaging/meta.json` and agree across channels.
- done: 0.0.4 is live on npm (`@sudsylint/sudsy`), PyPI (`sudsy`), the VS Code Marketplace, Open VSX, the Homebrew tap and the Scoop bucket; the README and `docs/editors-and-ci.md` install commands match what the jobs publish.
- open: winget. `Sudsy.Sudsy` is not in `microsoft/winget-pkgs`; the README lists no winget command. The `winget` input opens the pull request and needs the secret `WINGET_TOKEN`; the first submission is reviewed by Microsoft. Decides: the owner (token, first submission).
- done: Docker image `ghcr.io/bingsubandit/sudsy` (`docker` input of `release.yml`, `packaging/docker/Dockerfile`, linux amd64 + arm64, `GITHUB_TOKEN` only). It has no .NET runtime, so C# is not supported there (stated in `docs/editors-and-ci.md`). One-time, after the first push: set the package visibility to public in the GitHub package settings. Decides: the owner.
- open: crates.io (every crate is `publish = false`; `cargo binstall --git` works). Decides: whether to publish the CLI crate.
- open: `HOMEBREW_TAP_TOKEN` and `SCOOP_BUCKET_TOKEN` expiry, and the trusted publishers of every npm package, PyPI and the Marketplace (one-time setup in [ci-release.md](ci-release.md)). Decides: the owner, in the registries' settings.
- open: GitHub Action `action_tag`: the major tag `v0` does not exist until the first run with that input; the README of the action points at `@v0`. Decides: the owner, at publish time.
- open: a macOS and a Windows run of `sudsy init` and `check` from the published packages (CI smoke-tests the staged binary on every platform only for C# formatting). Decides: the owner or a platform-specific agent.

## Repository hygiene

- done: `LICENSE` (MIT), `SECURITY.md` (private GitHub advisory form, answer within 7 days), `CONTRIBUTING.md` (DCO, dev loop, links the code of conduct), `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1, contact Maia Coox by email or the security advisory form), issue forms.
- done: `THIRD-PARTY-NOTICES.md` lists every vendored grammar (`grammars/tree-sitter-*`), `third_party/` crate, data table and test input with its license; it ships in the archives, the npm and PyPI packages and the `.vsix`.
- done: the build leftovers `parser.obj`, `parser.exp`, `parser.lib`, `scanner.obj` of two grammar forks are removed from git and ignored.
- done: license notices of the crates.io dependencies: `about.toml` + `about.hbs` (cargo-about 0.9.3) generate `THIRD-PARTY-LICENSES.md` (`scripts/gen-notices.sh`, job `notices` of `release.yml`), shipped in every archive, wheel, npm package and the image; the `.vsix` also ships `THIRD-PARTY-LICENSES-NODE.md` (`editors/vscode/scripts/npm-licenses.mjs`, the npm packages the extension bundles). `deny.toml` holds the license allow list (one exception, `option-ext` MPL-2.0) and the advisory check; job `deny` of `ci.yml` runs it.
- open: `LICENSE` and `docs/ai/design/discoverability.md` carry the legal name of the copyright holder; the repository, packages and commits use the handle `bingsubandit`. Decides: the owner.
- open: `tree-sitter-xml` 0.7.0 ships no license file upstream, so `grammars/tree-sitter-xml/` has none; the notices cite its Cargo license field (MIT) and authors. Decides: the owner, whether to ask upstream.
- open: `AGENTS.md` and `CLAUDE.md` in the root are agent rules, visible to everyone. Decides: whether to keep them in the root.

## Languages on by default

- done: each `lang.yaml` has `enabled_by_default`; a language that is off is skipped with a note until the project writes `languages: { x: on }` ([../config/sudsy-yaml.md](../config/sudsy-yaml.md) `languages`).
- rule: a language is flipped to `true` in a commit when its README row says Ready (or "Lint only: Ready") and `docs/ai/bugs.md` has no open P0 or P1 row for it. Decides: the user or the lead; the parity, speed and first-use scripts set `SUDSY_ENABLE_ALL_LANGUAGES=1` and keep measuring every language.

## Human pages

- done: README, `docs/README.md` and `packaging/meta.json` give 38 languages (32 ready, 6 early); the support tables are generated (`cargo xtask codegen`).
- done: no private hostnames, agent names or personal paths in README, `docs/*.md`, `site/`, `packaging/`, the extension README and `package.json`.
- open: `docs/ai/` holds host paths of the agent machines (`/persist`, `/scratch` in `design/helm.md`, `design/mako.md`), and the legal name above. No secret or token value was found in the repository. Decides: the owner, whether the docs go public as they are.
