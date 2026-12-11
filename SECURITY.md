# Security policy

## Reporting a vulnerability

Report a vulnerability privately through GitHub: [Report a vulnerability](https://github.com/bingsubandit/sudsy/security/advisories/new) (the Security tab of this repository). Do not open a public issue for it.

Include the Sudsy version (`sudsy --version`), how you installed it, and the smallest input or config that shows the problem. You get an answer within 7 days; a confirmed issue is fixed in a release and credited in the advisory unless you ask otherwise.

## Supported versions

Only the latest release gets fixes.

## Scope

Sudsy reads your files and your `sudsy.yaml`, and runs WebAssembly plugins you configure in a sandbox. In scope, among others: a crafted source file or config that makes Sudsy write outside the files it was asked to change, run code, or read files it was not given; a plugin that escapes its sandbox; a release artifact or package that does not match this repository.
