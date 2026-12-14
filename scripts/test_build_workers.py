"""Exercise Make's worker defaults through a recording Cargo executable."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
CARGO = r'''#!/usr/bin/env python3
import json, os, sys
print(json.dumps({"args": sys.argv[1:], "jobs": os.environ.get("CARGO_BUILD_JOBS"),
                  "threads": os.environ.get("RUST_TEST_THREADS"),
                  "pools": [os.environ.get(name) for name in ("UV_THREADPOOL_SIZE", "GOMAXPROCS", "RAYON_NUM_THREADS")],
                  "budget": os.environ.get("BIOMCP_JOB_WORKERS")}))
# Stop the docs targets after recording their Cargo commands.
if os.environ.get("RECORD_DOCS") and any(name in sys.argv for name in (
    "grammar::reference::reference_matches_grammar", "grammar::reference::write_reference",
)):
    sys.exit(3)
'''


def main():
    with tempfile.TemporaryDirectory() as directory:
        tools = Path(directory)
        cargo = tools / "cargo"
        cargo.write_text(CARGO)
        cargo.chmod(0o755)
        base = {key: value for key, value in os.environ.items() if key not in {
            "RELAY_JOB_CORES", "PM_JOB_CORES", "CARGO_BUILD_JOBS", "RUST_TEST_THREADS", "MAKEFLAGS",
            "MFLAGS", "MAKELEVEL", "MAKEOVERRIDES", "BIOMCP_JOB_WORKERS",
            "UV_THREADPOOL_SIZE", "GOMAXPROCS", "RAYON_NUM_THREADS",
        }}
        base["PATH"] = str(tools) + os.pathsep + base["PATH"]
        cases = [
            ({}, None, None, None),
            ({"RELAY_JOB_CORES": "4", "PM_JOB_CORES": "2"}, "4", "4", "4"),
            ({"RELAY_JOB_CORES": "", "PM_JOB_CORES": "2.25"}, "2", "2", "2"),
            ({"PM_JOB_CORES": "0.5"}, "1", "1", "1"),
            ({"PM_JOB_CORES": "2.25", "CARGO_BUILD_JOBS": "4"}, "2", "2", "2"),
            ({"RELAY_JOB_CORES": "4", "CARGO_BUILD_JOBS": "-1"}, "4", "4", "4"),
            ({"RELAY_JOB_CORES": "4", "CARGO_BUILD_JOBS": "2", "RUST_TEST_THREADS": "3"}, "4", "2", "3"),
            ({"PM_JOB_CORES": "2", "RUST_TEST_THREADS": "5"}, "2", "2", "2"),
            ({"CARGO_BUILD_JOBS": "3", "RUST_TEST_THREADS": "4"}, None, "3", "4"),
        ]
        targets = {
            "test": [["test", "--workspace", "--locked"]],
            "plain-cli-build": [["build", "--locked", "-p", "biomcp", "--bin", "biomcp", "--timings"]],
            "ratchets": [
                ["build", "--locked", "-p", "biomcp", "--bin", "biomcp", "--timings"],
                ["test", "--locked", "-p", "biomcp", "--test", "ratchets"],
            ],
            "docs-check": [
                ["test", "--locked", "-p", "biomcp", "--test", "cases", "readme/"],
                ["test", "--locked", "-p", "biomcp", "--bin", "biomcp",
                 "grammar::reference::reference_matches_grammar"],
            ],
            "docs-generate": [
                ["build", "--locked", "-p", "biomcp", "--bin", "biomcp", "--timings"],
                ["test", "--locked", "-p", "biomcp", "--bin", "biomcp",
                 "grammar::reference::write_reference"],
            ],
        }
        if (ROOT / "site/astro.config.mjs").exists():
            targets["docs-check"][:0] = [
                ["test", "--locked", "-p", "biomcp", "--bin", "biomcp",
                 "grammar::reference::published_help_routes_exist", "--", "--exact", "--ignored",
                 "--nocapture"],
                ["test", "--locked", "-p", "biomcp", "--bin", "biomcp", "grammar::reference_contract::"],
                ["test", "--locked", "-p", "biomcp", "--test", "cases",
                 "schema-discovery/help-examples", "--", "--exact", "--ignored"],
            ]
        for settings, budget, jobs, threads in cases:
            for overrides, expected_jobs, expected_threads in (
                ([], jobs, threads),
                (["CARGO_BUILD_JOBS=6", "RUST_TEST_THREADS=7", "UV_THREADPOOL_SIZE=8",
                  "GOMAXPROCS=9", "RAYON_NUM_THREADS=1"], budget or "6", budget or "7"),
            ):
                for target, commands in targets.items():
                    result = subprocess.run(["make", "--no-print-directory", "-s", target, *overrides],
                                            cwd=ROOT, env=dict(base, RECORD_DOCS="1", **settings),
                                            capture_output=True, text=True)
                    assert result.returncode == (2 if target in {"docs-check", "docs-generate"} else 0), result.stderr
                    actual = [json.loads(line) for line in result.stdout.splitlines()]
                    expected = []
                    for command in commands:
                        arguments = command + (["--", "--test-threads", expected_threads]
                                               if command[0] == "test" and expected_threads and "--" not in command else [])
                        if "schema-discovery/help-examples" in command and expected_threads:
                            arguments += ["--test-threads", expected_threads]
                        if target == "docs-generate" and command[0] == "test":
                            arguments += ["--ignored"] if expected_threads else ["--", "--ignored"]
                        pools = [budget or "8", budget or "9", "1"] if overrides else [budget] * 3
                        expected.append({"args": arguments, "jobs": expected_jobs, "threads": expected_threads,
                                         "budget": budget, "pools": pools})
                    assert actual == expected, (settings, overrides, target, actual)
    print("Make honors core bookings and caller compiler/test worker overrides")


if __name__ == "__main__":
    main()
