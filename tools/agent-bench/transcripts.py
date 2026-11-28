"""transcripts.py BATCH.jsonl [--arms A,B]: per run, where the turns go, read from its stream-json transcript:
tool calls by kind, the post-edit hook calls, how many reported findings (exit 2) and how many a clean note
(`additionalContext`), the check runs after the agent's last edit, the stop hook
calls with their exit codes and whether they wrote files, the tool calls the agent made after the first
stop hook answered, and its check runs. One line per run, then the means per arm."""

import argparse
import collections
import json
import statistics


def analyse(path):
    out = collections.Counter()
    after_stop = False
    kinds = []  # the agent's tool calls in order
    for line in open(path, errors="replace"):
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if e.get("type") == "system" and e.get("subtype") == "hook_response":
            ev, code = e.get("hook_event"), e.get("exit_code")
            text = (e.get("stderr") or "") + (e.get("stdout") or "")
            if ev == "PostToolUse":
                out["post"] += 1
                out["post_findings"] += code == 2
                out["post_note"] += "additionalContext" in (e.get("stdout") or "")
            elif ev == "Stop":
                out["stop"] += 1
                out["stop_exit2"] += code == 2
                out["stop_wrote"] += "read them again" in text
                out["stop_message"] += "systemMessage" in (e.get("stdout") or "")
                after_stop = True
        elif e.get("type") == "assistant":
            for b in (e.get("message") or {}).get("content") or []:
                if b.get("type") != "tool_use":
                    continue
                name = b.get("name")
                cmd = (b.get("input") or {}).get("command", "")
                kind = (
                    "check"
                    if name == "Bash" and cmd.startswith("sudsy check")
                    else (
                        "test"
                        if name == "Bash"
                        and ("pytest" in cmd or "vitest" in cmd or "go test" in cmd)
                        else name
                    )
                )
                out[f"tool:{kind}"] += 1
                kinds.append(kind)
                out["tools"] += 1
                if after_stop:
                    out["tools_after_stop"] += 1
                    out[f"after_stop:{kind}"] += 1
    edits = [i for i, k in enumerate(kinds) if k in ("Edit", "Write", "MultiEdit")]
    out["check_after_edit"] = kinds[edits[-1] + 1 :].count("check") if edits else 0
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("batch")
    ap.add_argument("--arms")
    a = ap.parse_args()
    arms = a.arms.split(",") if a.arms else None
    rows = [json.loads(l) for l in open(a.batch) if l.strip()]
    keys = [
        "num_turns",
        "tools",
        "tool:Read",
        "tool:Edit",
        "tool:check",
        "check_after_edit",
        "tool:test",
        "post",
        "post_findings",
        "post_note",
        "stop",
        "stop_exit2",
        "stop_wrote",
        "stop_message",
        "tools_after_stop",
        "after_stop:Read",
    ]
    per_arm = collections.defaultdict(list)
    print("| Task | Arm | Rep | " + " | ".join(keys) + " |")
    print("|---|---|---|" + "---|" * len(keys))
    for r in sorted(rows, key=lambda r: (r["task"], r["cond"], r["rep"])):
        if arms and r["cond"] not in arms or not r.get("transcript"):
            continue
        c = analyse(r["transcript"])
        c["num_turns"] = r.get("num_turns") or 0
        per_arm[r["cond"]].append(c)
        print(
            f"| {r['task']} | {r['cond']} | {r['rep']} | "
            + " | ".join(str(c[k]) for k in keys)
            + " |"
        )
    print("\n| Arm | Runs | " + " | ".join(keys) + " |")
    print("|---|---|" + "---|" * len(keys))
    for arm, cs in sorted(per_arm.items()):
        print(
            f"| {arm} | {len(cs)} | "
            + " | ".join(f"{statistics.mean(c[k] for c in cs):.1f}" for k in keys)
            + " |"
        )


if __name__ == "__main__":
    main()
