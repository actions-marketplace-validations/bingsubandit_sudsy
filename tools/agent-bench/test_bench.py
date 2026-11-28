"""test_bench.py: checks of the harness itself (no subject, no cost). Run: python3 tools/agent-bench/test_bench.py"""

import json
import pathlib
import tempfile

import arms
import bench
from common import load_task, task_ids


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
                "version": "v2",
                "batch_info": {"batch": "t"},
                "out": out,
                "spent": 0.0,
            }
            bench.run_one(("chi-mount-self", "sudsy", 1, 0), ctx)
            rows = [json.loads(l) for l in out.read_text().splitlines()]
    finally:
        bench.setup = real
    assert len(rows) == 1, rows
    assert rows[0]["success"] is False and "No space left" in rows[0]["run_error"], (
        rows[0]
    )
    assert rows[0]["task"] == "chi-mount-self" and rows[0]["pairs"], rows[0]


def test_every_task_loads_with_known_pairs_and_a_resolved_policy():
    """A task names the task whose policy it shares (`policy = "<id>"`); load_task resolves it."""
    for tid in task_ids("v2"):
        t = load_task("v2", tid)
        assert set(t["pairs"]) <= set(arms.pairs()), tid
        assert ("E10" in t["pairs"]) == isinstance(t.get("policy"), dict), tid
        if "E10" in t["pairs"]:
            assert t["policy"]["rule"] in t["policy"]["files"].popitem()[0], tid


if __name__ == "__main__":
    test_a_run_that_crashes_before_verification_is_recorded()
    test_every_task_loads_with_known_pairs_and_a_resolved_policy()
    print("ok")
