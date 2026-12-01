"""Clippy findings on the Rust corpus (docs/ai/design/rust-lint.md): the reference run of the Rust lint leg.

Usage: python3 -I scripts/evidence_rust_clippy.py WORK_DIR [projects|files] [NAME...]
  projects: the batch 1 projects of tests/conformance/fetch-rust-corpus.sh, cloned at their pinned commits into
            WORK_DIR/src/<name> and linted with `cargo clippy --workspace --all-targets --no-deps` (default lints: the
            groups correctness, suspicious, style, complexity, perf, plus rustc's default-on lints). A project that does
            not build is recorded in WORK_DIR/skipped.tsv with the reason.
  files:    the single files of batch 2 that compile with std only: `clippy-driver --edition 2021 --crate-type lib`; a
            file that does not compile (missing crates) is recorded in skipped.tsv.
Output: WORK_DIR/findings.tsv (source, file, line, lint, level, message), one row per finding. The toolchain is the one of
rust-toolchain.toml (run it from the repository root). Heavy: run through scripts/long.sh.
"""

import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CORPUS = ROOT / "tests/conformance/corpus/rust"
PROJECTS = {
    "BurntSushi__ripgrep": (
        "BurntSushi/ripgrep",
        "3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f",
    ),
    "sharkdp__bat": ("sharkdp/bat", "c3fe143626d09b6b276093dc34fc44c51b17a9a9"),
    "sharkdp__fd": ("sharkdp/fd", "2e8648f10fe55af6258ab90ab889eb8b96033379"),
    "tokio-rs__tokio": ("tokio-rs/tokio", "854013a8cb7d1397e9d037315592dc1d2d55187d"),
    "serde-rs__serde": ("serde-rs/serde", "5be4690236e16d8a16d80f76703e59091ac3be2e"),
    "dtolnay__anyhow": ("dtolnay/anyhow", "c89c9b82b155f701a20eb4a9d3609ad09df5a62f"),
    "clap-rs__clap": ("clap-rs/clap", "4201754a400f676c9744da66383c89eb9f41af88"),
    "hyperium__hyper": ("hyperium/hyper", "55247767429fb29753f724b467869aa6203db532"),
    "alacritty__alacritty": (
        "alacritty/alacritty",
        "791efff6d74c66bee390c259e322626ca93aadb6",
    ),
    "starship__starship": (
        "starship/starship",
        "9110d4b7bed9e2ab37e045b2340a1927ec86b6a7",
    ),
    "rust-lang__mdBook": (
        "rust-lang/mdBook",
        "bd27e1236eafc6a779ea7e936e4c2fd7615806a3",
    ),
    "rust-lang__rust-analyzer": (
        "rust-lang/rust-analyzer",
        "9c74e78e01d7cd31663f4ecf71e65b1cc4b9ccb8",
    ),
}
BATCH1 = set(PROJECTS)
TEST_DATA = re.compile(r"/(ui|source|target|fixtures?|test_data|testdata|test-data)/")


def run(cmd, cwd, env=None, timeout=3600):
    return subprocess.run(
        cmd, cwd=cwd, env=env, capture_output=True, text=True, timeout=timeout
    )


def rows_of(stdout, source, own=False):
    """Findings of cargo's / rustc's JSON lines: (source, file, line, lint, level, message)."""
    for line in stdout.splitlines():
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if "reason" in m:
            m = m.get("message") or {}
        code = (m.get("code") or {}).get("code")
        spans = [s for s in m.get("spans", []) if s.get("is_primary")]
        if not code or not spans or m.get("level") not in ("warning", "error"):
            continue
        s = spans[0]
        f = s["file_name"]
        if not own and (f.startswith("/") or ".." in f.split("/")):
            continue  # a dependency or a generated file
        yield (
            source,
            f,
            s["line_start"],
            code,
            m["level"],
            m["message"].replace("\t", " ")[:160],
        )


def projects(work, names):
    findings, skipped = [], []
    for name in names:
        repo, sha = PROJECTS[name]
        src = work / "src" / name
        if not src.exists():
            src.mkdir(parents=True)
            run(["git", "init", "-q"], src)
            run(
                [
                    "git",
                    "fetch",
                    "-q",
                    "--depth",
                    "1",
                    f"https://github.com/{repo}",
                    sha,
                ],
                src,
            )
            run(["git", "checkout", "-q", "FETCH_HEAD"], src)
        env = {
            **os.environ,
            "RUSTUP_TOOLCHAIN": "1.99.0",
            "CARGO_TARGET_DIR": str(work / "target" / name),
        }
        r = run(
            [
                "cargo",
                "clippy",
                "--workspace",
                "--all-targets",
                "--no-deps",
                "--message-format=json",
                "--keep-going",
            ],
            src,
            env,
        )
        got = list(rows_of(r.stdout, name))
        if not got and r.returncode != 0:
            skipped.append(
                (
                    name,
                    "cargo clippy failed: " + r.stderr.strip().splitlines()[-1][:200]
                    if r.stderr.strip()
                    else "failed",
                )
            )
        findings += got
    return findings, skipped


def files(work):
    findings, skipped = [], []
    for f in sorted(CORPUS.rglob("*.rs")):
        rel = f.relative_to(CORPUS).as_posix()
        top = rel.split("/")[0]
        if top in BATCH1 or TEST_DATA.search("/" + rel):
            continue
        r = run(
            [
                "clippy-driver",
                "--edition",
                "2021",
                "--crate-type",
                "lib",
                "--emit=metadata",
                "--out-dir",
                str(work / "o"),
                "--error-format=json",
                "--cap-lints",
                "warn",
                str(f),
            ],
            ROOT,
            timeout=120,
        )
        got = list(rows_of(r.stderr, "files", True))
        errs = [l for l in r.stderr.splitlines() if '"level":"error"' in l]
        if errs:
            skipped.append((rel, "does not compile"))
            continue
        findings += [(s, rel, ln, c, lv, m) for (s, _f, ln, c, lv, m) in got]
    return findings, skipped


def main():
    work = Path(sys.argv[1]).resolve()
    work.mkdir(parents=True, exist_ok=True)
    mode = sys.argv[2] if len(sys.argv) > 2 else "projects"
    if mode == "projects":
        findings, skipped = projects(work, sys.argv[3:] or list(PROJECTS))
    else:
        findings, skipped = files(work)
    with open(work / f"findings-{mode}.tsv", "w", newline="\n") as o:
        for row in findings:
            o.write("\t".join(map(str, row)) + "\n")
    with open(work / f"skipped-{mode}.tsv", "w", newline="\n") as o:
        for row in skipped:
            o.write("\t".join(row) + "\n")
    print(f"{mode}: {len(findings)} findings, {len(skipped)} skipped")


if __name__ == "__main__":
    main()
