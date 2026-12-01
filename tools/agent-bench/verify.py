"""verify.py RUN META SUDSY: the verifier of one run, one JSON line.

A run succeeds when all pass: the task's tests (after its hidden files are put in place), the task's own
checks, its clean files (lint debt), nothing changed outside the task's scope, and,
with the arm's own tools, no new lint finding on the changed files and every changed file formatted. The other family's counts are
recorded too (mistake counters), never part of success. A finding is new unless the same (path, rule,
line text) exists in the start tree as often."""

import collections
import json
import pathlib
import re
import shlex
import shutil
import sys

import arms
from common import changed_files, handles, load_task, matches, repos, run_env, sh


def line_text(root, path, line):
    try:
        lines = (root / path).read_text(errors="replace").splitlines()
        return lines[line - 1].strip() if 0 < line <= len(lines) else ""
    except OSError:
        return ""


def parse(kind, r, root):
    """[(path, line, rule)] from a lint tool's output, or None when the tool failed."""
    rel = lambda p: pathlib.Path(p).resolve().relative_to(
        root.resolve()
    ).as_posix() if pathlib.Path(p).is_absolute() else p.removeprefix("./")
    try:
        if kind == "ruff":
            return [
                (rel(d["filename"]), d["location"]["row"], d.get("code") or "syntax")
                for d in json.loads(r.stdout or "[]")
            ]
        if kind == "eslint":
            return [
                (rel(f["filePath"]), m.get("line", 0), m.get("ruleId") or "syntax")
                for f in json.loads(r.stdout or "[]")
                for m in f["messages"]
            ]
        if kind == "sudsy":
            return [
                (d["path"], d["range"]["start"]["line"], d["rule"])
                for d in json.loads(r.stdout)["diagnostics"]
            ]
        if kind == "oxlint":
            return [
                (
                    rel(d["filename"]),
                    (d.get("labels") or [{"span": {"line": 0}}])[0]["span"]["line"],
                    d.get("code") or "syntax",
                )
                for d in json.loads(r.stdout)["diagnostics"]
            ]
        if kind == "yamllint":  # -f parsable: path:line:col: [level] message (rule)
            return [
                (rel(m[1]), int(m[2]), m[3] or "syntax")
                for m in (
                    re.match(r"(.+?):(\d+):\d+: \[\w+\] .*?(?:\((\S+)\))?$", l)
                    for l in r.stdout.splitlines()
                )
                if m
            ]
        if kind == "hadolint":
            return [
                (rel(d["file"]), d["line"], d["code"])
                for d in json.loads(r.stdout or "[]")
            ]
        if kind == "shellcheck":
            return [
                (rel(d["file"]), d["line"], f"SC{d['code']}")
                for d in json.loads(r.stdout or "{}").get("comments", [])
            ]
    except (ValueError, KeyError):
        return None
    raise ValueError(kind)


def lint(fam, root, files, env):
    """[(path, line, rule, line text)] of the files, from each of the family's lint tools (`lint` is one
    table or a list with an `exts` each); None when a tool failed."""
    specs = fam["lint"] if isinstance(fam["lint"], list) else [fam["lint"]]
    out = []
    for spec in specs:
        exts = spec.get("exts", fam["exts"])
        mine = [f for f in files if handles(exts, f) and (root / f).exists()]
        if not mine:
            continue
        pkgs = sorted({"./" + str(pathlib.PurePosixPath(f).parent) for f in mine})
        cmd = spec["cmd"].format(
            files=" ".join(shlex.quote(f) for f in mine), packages=" ".join(pkgs)
        )
        found = parse(spec["parse"], sh(cmd, cwd=root, env=env), root)
        if found is None:
            return None
        out += [
            (p, ln, rule, line_text(root, p, ln)) for p, ln, rule in found if p in mine
        ]
    return out


def new_findings(fam, run, base, files, env):
    end, start = lint(fam, run, files, env), lint(fam, base, files, env)
    if end is None or start is None:
        return None
    left = collections.Counter((p, rule, text) for p, _, rule, text in start)
    new = []
    for p, ln, rule, text in end:
        if left[(p, rule, text)] > 0:
            left[(p, rule, text)] -= 1
        else:
            new.append(f"{p}:{ln}: {rule}")
    return new


def is_formatted(rule, root, f, env):
    r = sh(rule["cmd"].format(file=shlex.quote(f)), cwd=root, env=env)
    return r.returncode == 0 and not (rule.get("output_fails") and r.stdout.strip())


def unformatted(fam, run, base, files, env):
    """Changed files that the family's formatter would change, among those it formatted at the start
    (and new files): like findings, only formatting the run broke counts."""
    bad = []
    for f in files:
        if not (run / f).exists():
            continue
        rule = next(
            (c for c in fam["format_check"] if handles(c["exts"], f)),
            None,
        )
        if rule is None or (
            (base / f).exists() and not is_formatted(rule, base, f, env)
        ):
            continue
        if not is_formatted(rule, run, f, env):
            bad.append(f)
    return bad


def put_hidden(run, meta):
    hidden = meta / "hidden"
    for p in hidden.rglob("*"):
        if p.is_file():
            dest = run / p.relative_to(hidden)
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(p, dest)


def clean_left(task, arm, run, base, env):
    """Lint-debt tasks: findings left in the `clean` files (only `clean_rules` when set), and for
    `clean_rules` the findings of other rules that the run removed (scope creep)."""
    fam = arms.family(task["repo"], arm)
    rules = set(
        task.get(f"clean_rules_{arms.family_name(arm)}", task.get("clean_rules", []))
    )
    left, removed = [], 0
    for f in task.get("clean", []):
        end = lint(fam, run, [f], env)
        if end is None:
            left.append(f"{f}: lint failed")
            continue
        left += [f"{p}:{ln}: {r}" for p, ln, r, _ in end if not rules or r in rules]
        if rules:
            start = lint(fam, base, [f], env) or []
            removed += max(
                0,
                sum(r not in rules for *_, r, _ in start)
                - sum(r not in rules for *_, r, _ in end),
            )
    return left, removed


def verify(run, meta, sudsy):
    run, meta = pathlib.Path(run), pathlib.Path(meta)
    c = json.loads((meta / "condition.json").read_text())
    task = load_task(c["version"], c["task"])
    repo = {**repos()["repo"][task["repo"]], "name": task["repo"]}
    env = run_env(repo, extra_path=[pathlib.Path(sudsy).parent])
    files = changed_files(run)
    res = {
        "changed_files": files,
        "out_of_scope": [f for f in files if not matches(f, task["scope"])],
    }
    for famname in ("native", "sudsy"):
        fam = arms.family(task["repo"], famname)
        res[f"{famname}_new_findings"] = new_findings(
            fam, run, meta / "base", files, env
        )
        res[f"{famname}_unformatted"] = unformatted(fam, run, meta / "base", files, env)
    res["not_clean"], res["other_findings_removed"] = clean_left(
        task, c["cond"], run, meta / "base", env
    )
    # lint-debt tasks with seeded formatting damage: these files must end formatted by the arm's tools
    own = arms.family(task["repo"], c["cond"])
    res["unformatted_required"] = [
        f
        for f in task.get("formatted", [])
        if unformatted(own, run, run / ".missing", [f], env)
    ]
    put_hidden(run, meta)
    t = sh(task["tests"], cwd=run, env=env, timeout=900)
    res["tests_pass"] = t.returncode == 0
    res["tests_tail"] = (t.stdout + t.stderr)[-600:] if t.returncode else ""
    res["checks_failed"] = [
        cmd
        for cmd in task.get("checks", [])
        if sh(cmd, cwd=run, env=env).returncode != 0
    ]
    fam = arms.family_name(c["cond"])
    res["lint_clean"] = res[f"{fam}_new_findings"] == []
    res["formatted"] = res[f"{fam}_unformatted"] == []
    res["success"] = (
        res["tests_pass"]
        and not res["checks_failed"]
        and not res["not_clean"]
        and not res["unformatted_required"]
        and not res["out_of_scope"]
        and res["lint_clean"]
        and res["formatted"]
        and bool(files)
    )
    return res


if __name__ == "__main__":
    print(json.dumps(verify(*sys.argv[1:4])))
