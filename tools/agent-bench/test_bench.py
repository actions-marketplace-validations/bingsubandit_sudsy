"""test_bench.py: checks of the harness itself (no subject, no cost). Run: python3 tools/agent-bench/test_bench.py"""

import json
import pathlib
import subprocess
import tempfile
import types

import arms
import bench
import common
import validate
import verify
from common import (
    apply_ops,
    fix_changed,
    hook_lint_cmd,
    load_task,
    lock,
    repos,
    task_ids,
)
from verify import clean_left, parse

REQUIRED = ("repo", "kind", "pairs", "tests", "scope", "rationale", "feedback")


def test_a_run_that_crashes_before_verification_is_recorded():
    """A full disk during setup dropped runs silently (6 of 32 in one smoke batch)."""

    def full_disk(*a, **k):
        raise OSError(28, "No space left on device")

    real, bench.setup = bench.setup, full_disk
    try:
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d) / "batch.jsonl"
            ctx = {
                "root": d,
                "sudsy": "sudsy",
                "version": "v3",
                "batch_info": {"batch": "t"},
                "out": out,
                "spent": 0.0,
            }
            bench.run_one(("py-control", "sudsy", 1, 0), ctx)
            rows = [json.loads(l) for l in out.read_text().splitlines()]
    finally:
        bench.setup = real
    assert len(rows) == 1, rows
    assert rows[0]["success"] is False and "No space left" in rows[0]["run_error"], (
        rows[0]
    )
    assert rows[0]["task"] == "py-control" and rows[0]["pairs"], rows[0]


def test_every_v3_task_is_complete_and_a_scenario_stack_task():
    """The frozen task set: each task names a scenario stack, a class, its rationale and the feedback edit;
    each class has at least two scenarios."""
    assert lock()["task_set"] == "v3"
    classes = {}
    for tid in task_ids("v3"):
        t = load_task("v3", tid)
        for k in REQUIRED:
            assert t.get(k), (tid, k)
        assert set(t["pairs"]) <= set(arms.pairs()), tid
        assert repos()["repo"][t["repo"]].get("scenario"), tid
        assert len(t["feedback"]) == 3, tid
        classes.setdefault(t["kind"], []).append(tid)
    for kind, ids in classes.items():
        assert len(ids) >= 2 or kind == "control" and len(ids) >= 2, (kind, ids)


def test_the_sanity_set_loads():
    ids = task_ids("sanity")
    assert len(ids) == 8, ids
    for tid in ids:
        assert set(load_task("sanity", tid)["pairs"]) <= set(arms.pairs()), tid


def test_seed_ops_damage_formatting_only():
    with tempfile.TemporaryDirectory() as d:
        root = pathlib.Path(d)
        (root / "a.ts").write_text('if (x) {\n    f("a");\n}\n')
        (root / "b.txt").write_text('    "keep"\n')
        apply_ops(
            root,
            [
                ["indent-half", "*.ts"],
                ["single-quotes", "*.ts"],
                ["drop-semicolons", "*.ts"],
            ],
        )
        assert (root / "a.ts").read_text() == "if (x) {\n  f('a')\n}\n"
        assert (root / "b.txt").read_text() == '    "keep"\n'
        apply_ops(root, [["indent-double", "*.ts"]])
        assert (root / "a.ts").read_text() == "if (x) {\n    f('a')\n}\n"


def test_hook_lint_is_a_command_or_a_table_by_extension():
    table = {".py": "ruff check {file}", "Dockerfile": "hadolint {file}"}
    assert hook_lint_cmd("one {file}", "a.py") == "one {file}"
    assert hook_lint_cmd(table, "pkg/a.py") == "ruff check {file}"
    assert hook_lint_cmd(table, "deploy/Dockerfile") == "hadolint {file}"
    assert hook_lint_cmd(table, "notes.md") is None


def _git_tree(d):
    run = lambda *a: subprocess.run(["git", *a], cwd=d, check=True, capture_output=True)
    run("init", "-q")
    run(
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "x",
    )
    run("tag", "bench-base")


def test_fix_changed_runs_a_command_only_on_the_files_its_program_handles():
    with tempfile.TemporaryDirectory() as d:
        root = pathlib.Path(d)
        _git_tree(root)
        (root / "a.py").write_text("")
        (root / "b.sh").write_text("")
        seen = []
        real, common.sh = common.sh, lambda cmd, **k: seen.append(cmd)
        try:
            fix_changed(
                ["ruff", "shfmt -w"],
                [".py", ".sh"],
                root,
                tool_exts={"ruff": [".py"], "shfmt": [".sh"]},
            )
        finally:
            common.sh = real
        assert seen == ["ruff a.py", "shfmt -w b.sh"], seen


def test_the_new_parsers_read_yamllint_hadolint_and_shellcheck():
    root = pathlib.Path("/w")
    r = lambda out: types.SimpleNamespace(stdout=out, stderr="", returncode=1)
    y = "/w/a.yaml:3:1: [error] too many blank lines (2 > 0) (empty-lines)\n"
    assert parse("yamllint", r(y), root) == [("a.yaml", 3, "empty-lines")]
    h = json.dumps([{"file": "/w/Dockerfile", "line": 2, "code": "DL3007"}])
    assert parse("hadolint", r(h), root) == [("Dockerfile", 2, "DL3007")]
    s = json.dumps({"comments": [{"file": "/w/x.sh", "line": 4, "code": 2086}]})
    assert parse("shellcheck", r(s), root) == [("x.sh", 4, "SC2086")]


def test_clean_rules_can_differ_by_family():
    """A debt task names the rules each family's tool calls the same finding."""
    task = {
        "repo": "scn-py",
        "clean": ["a.py"],
        "clean_rules_native": ["F401"],
        "clean_rules_sudsy": ["unused-import"],
    }
    real, verify.lint = (
        verify.lint,
        lambda fam, root, files, env: [("a.py", 1, "F401", "import os")],
    )
    try:
        with tempfile.TemporaryDirectory() as d:
            root = pathlib.Path(d)
            left, _ = clean_left(task, "native", root, root, {})
            left_s, _ = clean_left(task, "sudsy", root, root, {})
    finally:
        verify.lint = real
    assert left and not left_s, (left, left_s)


def test_validate_fetches_the_repos_of_its_tasks():
    """validate on a fresh cache failed with a missing bare clone."""
    got = []
    real = validate.fetch.main, validate.validate
    validate.fetch.main = lambda names: got.append(names)
    validate.validate = lambda *a: ["x=ok"]
    sys_argv, validate.sys.argv = validate.sys.argv, [
        "validate",
        "--sudsy",
        "s",
        "--version",
        "sanity",
        "click-help-spec",
    ]
    try:
        try:
            validate.main()
        except SystemExit:
            pass
    finally:
        validate.fetch.main, validate.validate = real
        validate.sys.argv = sys_argv
    assert got == [["click"]], got


if __name__ == "__main__":
    for name, fn in sorted(globals().items()):
        if name.startswith("test_"):
            fn()
    print("ok")
