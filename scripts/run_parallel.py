#!/usr/bin/env python3
"""Run independent Python test scripts in parallel within the job worker budget."""
from concurrent.futures import ThreadPoolExecutor
import os
import subprocess
import sys
import time


def worker_count(task_count):
    raw = os.environ.get("BIOMCP_JOB_WORKERS", "").strip()
    if raw.isascii() and raw.isdecimal() and int(raw) > 0:
        cap = int(raw)
    else:
        cap = min(6, os.cpu_count() or 4)
    return min(task_count, max(1, cap))


def command_for(target):
    if target.endswith(".py"):
        return [sys.executable, target]
    return [sys.executable, "-m", "unittest", target]


def run_one(target):
    started = time.monotonic()
    result = subprocess.run(
        command_for(target),
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        errors="replace",
    )
    return target, result.returncode, time.monotonic() - started, result.stdout


def main(argv=None):
    targets = list(sys.argv[1:] if argv is None else argv)
    if not targets:
        sys.stderr.write("run_parallel.py requires at least one test target\n")
        return 2
    workers = worker_count(len(targets))
    with ThreadPoolExecutor(max_workers=workers) as pool:
        results = list(pool.map(run_one, targets))
    failed = []
    first_code = 0
    for target, code, elapsed, output in results:
        status = "ok" if code == 0 else f"exit={code}"
        sys.stdout.write(f"script-test {target} {status} ({elapsed:.2f}s)\n")
        if code != 0:
            failed.append(target)
            if not first_code:
                first_code = code
            if output:
                sys.stdout.write(output)
                if not output.endswith("\n"):
                    sys.stdout.write("\n")
    sys.stdout.flush()
    if failed:
        sys.stderr.write(f"script-tests failed: {', '.join(failed)}\n")
        sys.stderr.flush()
    return first_code


if __name__ == "__main__":
    raise SystemExit(main())
