#!/usr/bin/env python3
"""fetch.py SECTION...: builds the corpus of a language section from the pinned projects of repos.toml.

Per project: a shallow blobless fetch of the pinned commit, the file list of the tree, the files of the section
(per_repo of them, spread over the tree by a hash of the path, size limits, no vendored, test or generated code)
and the config files of the formatter tools (config_map.toml `files`) are checked out and copied to
  WORK/corpus/<section>/<owner__name>/<path>     the files the sweep formats
  WORK/confs/<owner__name>/<path>                the config files configs.py reads
The clone is deleted at once. Writes WORK/corpus/<section>/files.json (project -> file list).
"""

import fnmatch
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tomllib
from concurrent.futures import ThreadPoolExecutor

from lib import EXCLUDE_RE, GENERATED_RE, HERE, WORK, load_repos, matches, split_pin

ENV = dict(os.environ, GIT_TERMINAL_PROMPT="0")
MIN_BYTES = 120


def git(cwd, *args, inp=None):
    return subprocess.run(
        ["git", *args], cwd=cwd, capture_output=True, input=inp, timeout=600, env=ENV
    )


def conf_names():
    with open(os.path.join(HERE, "config_map.toml"), "rb") as f:
        c = tomllib.load(f)["files"]
    return c["names"], set(c["root_only"])


def pick(paths, n):
    return sorted(paths, key=lambda p: hashlib.sha1(p.encode()).hexdigest())[:n]


def fetch_one(args):
    sec_name, sec, repo = args
    name, sha = split_pin(repo)
    key = name.replace("/", "__")
    clone = os.path.join(WORK, "clones", sec_name, key)
    shutil.rmtree(clone, ignore_errors=True)
    os.makedirs(clone)
    try:
        if not sha:
            return key, None, "unpinned"
        git(clone, "init", "-q")
        git(clone, "remote", "add", "origin", f"https://github.com/{name}.git")
        r = git(
            clone, "fetch", "-q", "--depth", "1", "--filter=blob:none", "origin", sha
        )
        if r.returncode:
            return key, None, "fetch failed: " + r.stderr.decode()[-120:]
        tree = (
            git(clone, "ls-tree", "-r", "--name-only", "-z", "FETCH_HEAD")
            .stdout.decode("utf8", "replace")
            .split("\0")
        )
        tree = [p for p in tree if p]
        cands = [p for p in tree if matches(p, sec) and not EXCLUDE_RE.search(p)]
        names, root_only = conf_names()
        confs = []
        if not os.path.exists(os.path.join(WORK, "confs", key)):
            for p in tree:
                base = p.rsplit("/", 1)[-1]
                depth = p.count("/")
                if (
                    any(fnmatch.fnmatchcase(base, n) for n in names)
                    and (depth == 0 or (depth <= 2 and base not in root_only))
                    and not EXCLUDE_RE.search(p)
                ):
                    confs.append(p)
            confs = pick(confs, 12)
        want = pick(cands, sec.get("per_repo", 10) * 2)
        todo = want + confs
        if todo:
            git(
                clone,
                "checkout",
                "-q",
                "FETCH_HEAD",
                "--pathspec-from-file=-",
                "--pathspec-file-nul",
                inp=("\0".join(todo) + "\0").encode(),
            )
        kept = []
        max_b = sec.get("max_kb", 60) * 1024
        for p in want:
            fp = os.path.join(clone, p)
            if not os.path.isfile(fp):
                continue
            size = os.path.getsize(fp)
            if size < sec.get("min_bytes", MIN_BYTES) or size > max_b:
                continue
            with open(fp, "rb") as f:
                head = f.read(600)
            if GENERATED_RE.search(head):
                continue
            kept.append(p)
            if len(kept) >= sec.get("per_repo", 10):
                break
        for p in kept:
            dst = os.path.join(WORK, "corpus", sec_name, key, p)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copyfile(os.path.join(clone, p), dst)
        for p in confs:
            fp = os.path.join(clone, p)
            if os.path.isfile(fp) and os.path.getsize(fp) < 300 * 1024:
                dst = os.path.join(WORK, "confs", key, p)
                os.makedirs(os.path.dirname(dst), exist_ok=True)
                shutil.copyfile(fp, dst)
        if not os.path.exists(os.path.join(WORK, "confs", key)):
            os.makedirs(os.path.join(WORK, "confs", key), exist_ok=True)
        return key, kept, f"{len(cands)} candidates"
    except Exception as e:  # keep going with the other projects
        return key, None, f"error {e}"
    finally:
        shutil.rmtree(clone, ignore_errors=True)


def main(sections):
    cfg = load_repos()
    if sections == ["all"]:
        sections = [k for k in cfg if k != "python"]
    for s in sections:
        sec = cfg[s]
        out = os.path.join(WORK, "corpus", s)
        shutil.rmtree(out, ignore_errors=True)
        os.makedirs(out)
        jobs = [(s, sec, r) for r in sec["repos"]]
        res = {}
        with ThreadPoolExecutor(6) as ex:
            for key, kept, note in ex.map(fetch_one, jobs):
                if kept is None:
                    print(f"[{s}] {key}: {note}", file=sys.stderr)
                else:
                    res[key] = kept
        with open(os.path.join(out, "files.json"), "w") as f:
            json.dump({"repos": sec["repos"], "files": res}, f)
        n = sum(len(v) for v in res.values())
        print(
            f"{s}: {sum(1 for v in res.values() if v)} projects with files of {len(jobs)}, {n} files"
        )


if __name__ == "__main__":
    main(sys.argv[1:])
