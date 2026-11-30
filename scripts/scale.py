#!/usr/bin/env python3
"""Memory and time of `sudsy check` and `sudsy format --check` on a very large repository, under a cap.

Usage: scripts/scale.py SUDSY OWNER/REPO WORKDIR [CAP_MB]   (an existing folder instead of OWNER/REPO is used as it is)

Shallow-clones the repository into WORKDIR, runs both commands in it inside a memory cgroup of CAP_MB
(`systemd-run --scope -p MemoryMax`, through sudo; `ulimit -v` of three times the cap when that is not
available), prints one line per command with the peak resident memory and wall time, and appends them
as a table to $GITHUB_STEP_SUMMARY. Exit 1 when a run is killed (a signal, the cap) or crashes (an exit
status above 2: 1 is findings, 2 is a file that could not be processed) or its peak is above the cap.
"""

import os
import resource
import shutil
import subprocess
import sys
import time


def capped(command, cap_mb):
    if shutil.which("systemd-run") and shutil.which("sudo"):
        probe = subprocess.run(
            ["sudo", "-n", "systemd-run", "--scope", "-q", "true"],
            capture_output=True,
        )
        if probe.returncode == 0:
            return (
                [
                    "sudo",
                    "-n",
                    "systemd-run",
                    "--scope",
                    "-q",
                    f"--uid={os.getuid()}",
                    f"--gid={os.getgid()}",
                    "-p",
                    f"MemoryMax={cap_mb}M",
                    "-p",
                    "MemorySwapMax=0",
                    "--",
                ]
                + command,
                None,
            )
    kib = cap_mb * 3 * 1024
    return (
        command,
        lambda: resource.setrlimit(resource.RLIMIT_AS, (kib * 1024, kib * 1024)),
    )


def run(sudsy, cwd, args, cap_mb):
    command, limit = capped([sudsy] + args, cap_mb)
    start = time.time()
    done = subprocess.run(
        command,
        cwd=cwd,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        preexec_fn=limit,
    )
    seconds = time.time() - start
    # ru_maxrss of the children is a high-water mark over all of them: runs go one per process of ours.
    peak = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss / 1024
    tail = done.stderr.decode(errors="replace").strip().splitlines()[-1:]
    return done.returncode, seconds, peak, tail


def main():
    sudsy, repo, work = sys.argv[1:4]
    cap_mb = int(sys.argv[4]) if len(sys.argv) > 4 else 4096
    target = (
        repo if os.path.isdir(repo) else os.path.join(work, repo.replace("/", "__"))
    )
    if not os.path.isdir(target):
        subprocess.run(
            [
                "git",
                "clone",
                "--depth",
                "1",
                "--quiet",
                f"https://github.com/{repo}.git",
                target,
            ],
            check=True,
        )
    files = sum(
        len(names)
        for root, _, names in os.walk(target)
        if ".git" not in root.split(os.sep)
    )
    rows, failed = [], False
    for args in (["check"], ["format", "--check"]):
        # One process of ours per run, so that the high-water mark is the run's own.
        child = subprocess.run(
            [
                sys.executable,
                os.path.abspath(__file__),
                "--one",
                sudsy,
                target,
                str(cap_mb),
            ]
            + args,
            capture_output=True,
            text=True,
        )
        line = child.stdout.strip()
        print(line, flush=True)
        rows.append((" ".join(args), line))
        failed |= child.returncode != 0
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", newline="\n") as out:
            out.write(
                f"### {repo} ({files} files, cap {cap_mb} MB)\n\n| command | result |\n| --- | --- |\n"
            )
            for name, line in rows:
                out.write(f"| `sudsy {name}` | {line} |\n")
            out.write("\n")
    sys.exit(1 if failed else 0)


def one():
    sudsy, cwd, cap, *args = sys.argv[2:]
    cap_mb = int(cap)
    code, seconds, peak, tail = run(sudsy, cwd, args, cap_mb)
    bad = code < 0 or code > 2 or peak > cap_mb
    why = "killed by signal %d" % -code if code < 0 else "exit %d" % code
    print(
        f"{'FAILED' if bad else 'ok'}: {why}, peak {peak:.0f} MB, {seconds:.1f} s {tail}"
    )
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    one() if len(sys.argv) > 1 and sys.argv[1] == "--one" else main()
