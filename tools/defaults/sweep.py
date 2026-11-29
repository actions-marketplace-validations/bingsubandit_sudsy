#!/usr/bin/env python3
"""sweep.py [--jobs N] SECTION...|all: formats the corpus of a section (fetch.py) once per candidate value of every
format option, all other options at their defaults, and records per value the files left unchanged and the lines changed.

Candidates (the option table is schema/sudsy.schema.json): every enum value, both booleans, indent_size 2/4/8,
line_width 80/100/120, other integers default-1, default, default+1 and twice the default (within the schema's range).
Array options are not swept. The result goes to data/<section>.json under "sweep".
"""

import json
import os
import re
import shutil
import subprocess
import sys
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor

from lib import DATA, SUDSY, WORK, load_repos, schema_options

GIT = [
    "git",
    "-c",
    "core.autocrlf=false",
    "-c",
    "core.safecrlf=false",
    "-c",
    "user.name=x",
    "-c",
    "user.email=x@x",
]
KEEPISH = {"keep", "preserve", "auto", "inherit", "no_change", "leave"}
ERR = re.compile(r"^error: (.+?): ", re.M)


def candidates(name, d):
    t = d.get("type")
    if t == "boolean":
        return [True, False]
    if "enum" in d:
        return list(d["enum"])
    if t == "integer":
        dflt, lo, hi = d["default"], d.get("minimum", 0), d.get("maximum", 10**6)
        if name == "indent_size":
            c = {2, 4, 8, dflt}
        elif name == "line_width":
            c = {80, 100, 120, dflt}
        else:
            c = {dflt, dflt - 1, dflt + 1, dflt * 2 if dflt else 2}
        return sorted(v for v in c if lo <= v <= hi)
    return None


def yaml_value(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, int):
        return str(v)
    return '"' + str(v) + '"'


def run(wd, section, files, opt=None, val=None, extra=None):
    cfg = os.path.join(wd, "sudsy.yaml")
    if opt is None:
        if os.path.exists(cfg):
            os.remove(cfg)
    else:
        with open(cfg, "w") as f:
            f.write(f"{section}:\n  format:\n    {opt}: {yaml_value(val)}\n")
            for k, v in (extra or {}).items():
                f.write(f"    {k}: {yaml_value(v)}\n")
    t = time.time()
    r = subprocess.run(
        [SUDSY, "format", *files], cwd=wd, capture_output=True, text=True, timeout=1800
    )
    dt = time.time() - t
    failed = set(ERR.findall(r.stderr))
    bad_cfg = "sudsy.yaml" in failed
    failed.discard("sudsy.yaml")
    # a config error or a crash (stack overflow, panic): the run says nothing
    cfg_error = (
        bad_cfg or r.returncode not in (0, 1, 2) or (r.returncode != 0 and not failed)
    )
    out = subprocess.run(
        [*GIT, "diff", "--numstat"], cwd=wd, capture_output=True, text=True
    ).stdout
    changed, lines = 0, 0
    for l in out.splitlines():
        a, d, _ = l.split("\t", 2)
        changed += 1
        lines += max(int(a) if a.isdigit() else 0, int(d) if d.isdigit() else 0)
    subprocess.run([*GIT, "checkout", "-q", "--", "."], cwd=wd)
    return {
        "changed": changed,
        "lines": lines,
        "failed": len(failed),
        "failed_files": sorted(failed),
        "cfg_error": cfg_error,
        "err": r.stderr[:300] if cfg_error or r.returncode else "",
        "secs": round(dt, 2),
    }


def sweep_section(section):
    opts = schema_options().get(section)
    src = os.path.join(WORK, "corpus", section)
    if not opts or not os.path.isdir(src):
        return section, None
    wd = os.path.join(WORK, "sweep", section)
    shutil.rmtree(wd, ignore_errors=True)
    shutil.copytree(src, wd)
    os.remove(os.path.join(wd, "files.json"))
    subprocess.run([*GIT, "init", "-q"], cwd=wd)
    subprocess.run([*GIT, "add", "-A", "-f"], cwd=wd, capture_output=True)
    subprocess.run(
        [*GIT, "commit", "-q", "-m", "c", "--no-gpg-sign"], cwd=wd, capture_output=True
    )
    allfiles = sorted(
        subprocess.run(
            [*GIT, "ls-files", "-z"], cwd=wd, capture_output=True, text=True
        ).stdout.split("\0")
    )
    allfiles = ["./" + f for f in allfiles if f]
    t0 = time.time()
    base = run(wd, section, allfiles)
    rejected = set(
        "./" + f if not f.startswith("./") else f for f in base["failed_files"]
    )
    files = [f for f in allfiles if f not in rejected]
    if len(rejected) > 0.9 * len(allfiles):
        shutil.rmtree(wd, ignore_errors=True)
        return section, {
            "meta": {
                "files_total": len(allfiles),
                "unavailable": base["err"] or "almost every file rejected",
            },
            "options": {},
        }
    base = run(wd, section, files)
    runs = 2
    result = {}
    for opt, d in sorted(opts.items()):
        cands = candidates(opt, d)
        if cands is None:
            continue
        entry = {
            "default": d.get("default"),
            "type": "enum" if "enum" in d else d["type"],
            "values": {},
        }
        for v in cands:
            key = str(v).lower() if isinstance(v, bool) else str(v)
            if v == d.get("default") and type(v) is type(d.get("default")):
                r = dict(base)
            else:
                r = run(wd, section, files, opt, v)
                runs += 1
            entry["values"][key] = {
                k: r[k]
                for k in ("changed", "lines", "failed", "cfg_error", "err")
                if r[k] or k in ("changed", "lines")
            }
        result[opt] = entry
    joint = {}
    if "indent_style" in opts and "indent_size" in opts:
        # indent_size means nothing under tabs, so the two are swept together: every style/width pair that is common
        for n in (2, 4, 8):
            joint[f"space{n}"] = run(
                wd, section, files, "indent_style", "space", {"indent_size": n}
            )
        joint["tab"] = run(wd, section, files, "indent_style", "tab")
        runs += 4
        joint = {
            k: {x: v[x] for x in ("changed", "lines", "failed", "cfg_error") if x in v}
            for k, v in joint.items()
        }
    meta = {
        "sudsy": subprocess.run(
            [SUDSY, "--version"], capture_output=True, text=True
        ).stdout.strip(),
        "projects_listed": len(load_repos()[section]["repos"]),
        "projects": len({f.split("/")[1] for f in files}),
        "files_per_project": dict(
            sorted(Counter(f.split("/")[1] for f in files).items())
        ),
        "files_total": len(allfiles),
        "files_swept": len(files),
        "files_rejected": len(rejected),
        "rejected_sample": sorted(rejected)[:5],
        "runs": runs,
        "runtime_s": round(time.time() - t0, 1),
        "baseline_changed": base["changed"],
        "baseline_lines": base["lines"],
    }
    shutil.rmtree(wd, ignore_errors=True)
    return section, {"meta": meta, "options": result, "joint_indent": joint}


def main(argv):
    jobs = 3
    if argv and argv[0] == "--jobs":
        jobs = int(argv[1])
        argv = argv[2:]
    cfg = load_repos()
    secs = [k for k in cfg] if argv == ["all"] else argv
    # the largest corpora first so the long ones start early
    secs.sort(
        key=lambda s: -len(cfg[s]["repos"])
        * (3 if s in ("csharp", "c", "cpp", "kotlin", "js", "java") else 1)
    )
    os.makedirs(DATA, exist_ok=True)
    with ThreadPoolExecutor(jobs) as ex:
        for section, res in ex.map(sweep_section, secs):
            if res is None:
                print(f"{section}: no options or no corpus", file=sys.stderr)
                continue
            p = os.path.join(DATA, f"{section}.json")
            data = json.load(open(p)) if os.path.exists(p) else {"section": section}
            data["sweep"] = res
            with open(p, "w", newline="\n") as f:
                json.dump(data, f, indent=1, sort_keys=True)
            m = res["meta"]
            if "unavailable" in m:
                print(f"{section}: unavailable: {m['unavailable'][:120]}", flush=True)
                continue
            print(
                f"{section}: {m['files_swept']} files ({m['files_rejected']} rejected), {m['runs']} runs, {m['runtime_s']} s",
                flush=True,
            )


if __name__ == "__main__":
    main(sys.argv[1:])
