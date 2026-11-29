#!/usr/bin/env python3
"""Pins every project of repos.toml that has no `@<commit>` yet to the current HEAD of its default branch
(`git ls-remote`). A project that cannot be resolved is printed and dropped from the file."""

import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from lib import HERE

ENV = dict(os.environ, GIT_TERMINAL_PROMPT="0")


def resolve(name):
    try:
        r = subprocess.run(
            ["git", "ls-remote", f"https://github.com/{name}.git", "HEAD"],
            capture_output=True,
            text=True,
            timeout=60,
            env=ENV,
        )
        sha = r.stdout.split()[0] if r.stdout.strip() else ""
    except Exception:
        sha = ""
    return name, sha


def main():
    path = os.path.join(HERE, "repos.toml")
    text = open(path).read()
    names = sorted(set(re.findall(r'"([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)"', text)))
    with ThreadPoolExecutor(16) as ex:
        pins = dict(ex.map(resolve, names))
    bad = [n for n, s in pins.items() if not s]
    for n in bad:
        print("unresolved, dropped:", n, file=sys.stderr)

    def sub(m):
        n = m.group(1)
        if not pins.get(n):
            return ""
        return f'"{n}@{pins[n]}"'

    text = re.sub(
        r'"([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)"(, ?)?',
        lambda m: (sub(m) + (m.group(2) or "")) if pins.get(m.group(1)) else "",
        text,
    )
    text = re.sub(r"\n,", "\n", text)
    with open(path, "w", newline="\n") as f:
        f.write(text)
    print(f"{len(names)} projects, {len(bad)} dropped")


if __name__ == "__main__":
    main()
