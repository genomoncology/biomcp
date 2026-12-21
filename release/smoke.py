#!/usr/bin/env python3
"""Run one installed executable with copied fixtures and no checkout dependency."""
import concurrent.futures
import json
import math
import os
import re
import shutil
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import threading

if __package__:
    from .test_wait import WAIT_MULTIPLIER, machine_wait
else:
    from test_wait import WAIT_MULTIPLIER, machine_wait

SCHEMA_ID = "biomcp.problem/2"
FIRST_OPEN_PROCESSES = 8
INSTALLED_SCOPES = ("full", "os-smoke")
OS_SMOKE_CASE_FILTERS = (
    "housekeeping/",
    "local-file-persistence/",
    "store-clean/",
    "store-coexistence/",
    "cache-resilience/filesystem-failure-keeps-kind",
    "cache-resilience/checked-gene-survives-write-contention",
    "saved-work/",
    "mcp-parity/tool-metadata",
    "mcp-parity/versions-and-validation",
    "mcp-parity/correlated-calls-drain-on-eof",
    "mcp-parity/stdio-command-refusal-reasons",
    "variant-alphagenome/alphagenome-native-groups-local-tls",
    "/readme/",
    "/schema/",
)


def configured_timeout_seconds(name, default):
    try:
        value = float(os.environ.get(name, default))
    except ValueError:
        raise ValueError(f"{name} must be a positive finite number") from None
    if not math.isfinite(value) or value <= 0:
        raise ValueError(f"{name} must be a positive finite number")
    return value


# Later channels get a fixed multiple of the first channel's time, because a shared
# runner can slow down between channels. The ceiling still stops a hung suite, and
# the floor gives a fast first sample startup headroom.
SUITE_TIMEOUT_FLOOR_SECONDS = configured_timeout_seconds("BIOMCP_SUITE_TIMEOUT_FLOOR_SECONDS", "60")
SUITE_TIMEOUT_MULTIPLE = configured_timeout_seconds("BIOMCP_SUITE_TIMEOUT_MULTIPLE", "3")
SUITE_TIMEOUT_CEILING_SECONDS = configured_timeout_seconds("BIOMCP_SUITE_TIMEOUT_CEILING_SECONDS", "2400")


def later_suite_timeout(elapsed):
    """Limit for a later channel's suite, from the first channel's elapsed seconds."""
    return max(SUITE_TIMEOUT_FLOOR_SECONDS, min(elapsed * SUITE_TIMEOUT_MULTIPLE, SUITE_TIMEOUT_CEILING_SECONDS))


def phase(name):
    """Retain a fixed stage name independently of buffered runner output."""
    path = os.environ.get("BIOMCP_SMOKE_PHASE_FILE")
    if path:
        with Path(path).open("a") as output:
            output.write(json.dumps({"phase": name, "pid": os.getpid(),
                                     "monotonic_ns": time.monotonic_ns()}) + "\n")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def environment(root):
    # No host keys, proxies, configuration, warm caches, or build PATH.
    root = Path(root).resolve()
    temporary = root / "tmp"
    temporary.mkdir(exist_ok=True)
    env = {"HOME": str(root / "home"), "USERPROFILE": str(root / "home"),
            "XDG_CONFIG_HOME": str(root / "config"), "XDG_CACHE_HOME": str(root / "cache"),
            "APPDATA": str(root / "config"), "LOCALAPPDATA": str(root / "cache"),
            "TMPDIR": str(temporary), "TMP": str(temporary), "TEMP": str(temporary)}
    # Winsock needs the operating system directory, even without a console.
    if os.name == "nt" and "SystemRoot" in os.environ:
        env["SystemRoot"] = os.environ["SystemRoot"]
    if WAIT_MULTIPLIER in os.environ:
        env[WAIT_MULTIPLIER] = os.environ[WAIT_MULTIPLIER]
    return env


def cache_first_opens(binary, root, workers=FIRST_OPEN_PROCESSES):
    """Real installed commands share one fresh cache, with no lock observer."""
    root = Path(root).resolve()
    root.mkdir(parents=True, exist_ok=True)
    env = environment(root)
    for name in ["home", "config", "cache"]:
        (root / name).mkdir()
    configuration = root / "config/biomcp"
    configuration.mkdir()
    (configuration / "config.json").write_text(json.dumps({"disable_sources": ["open", "noncommercial", "licensed"]}))
    barrier = threading.Barrier(workers + 1, timeout=machine_wait(60))
    for index in range(workers):
        (root / f"{index:02}-sqlite.jsonl").write_bytes(b"")

    def run(index):
        local = dict(env, BIOMCP_SQLITE_DIAGNOSTICS=str(root / f"{index:02}-sqlite.jsonl"))
        barrier.wait()
        started = time.monotonic_ns()
        with (root / f"{index:02}.stdout").open("wb") as stdout, (root / f"{index:02}.stderr").open("wb") as stderr:
            try:
                result = subprocess.run([str(binary), "health", "--offline"], env=local,
                                        stdout=stdout, stderr=stderr, timeout=machine_wait(60))
                status = result.returncode
            except subprocess.TimeoutExpired:
                status = "watchdog"
        record = {"worker": index, "dispatch_start_ns": started,
                  "duration_ms": (time.monotonic_ns() - started) / 1e6, "exit": status}
        (root / f"{index:02}-exec.json").write_text(json.dumps(record) + "\n")
        return record

    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        futures = [pool.submit(run, index) for index in range(workers)]
        empty = not any((root / "cache").iterdir())
        release = {"monotonic_ns": time.monotonic_ns(), "unix_ns": time.time_ns(),
                   "host_load": os.getloadavg() if hasattr(os, "getloadavg") else None,
                   "empty_cache": empty}
        barrier.wait()
        records = [future.result() for future in futures]
    (root / "barrier.json").write_text(json.dumps(release) + "\n")
    diagnostics = [json.loads(line) for index in range(workers)
                   for line in (root / f"{index:02}-sqlite.jsonl").read_text().splitlines()]
    record = {"host_load": release["host_load"], "empty_cache_before_release": empty,
              "dispatch_spread_ms": (max(row["dispatch_start_ns"] for row in records) - min(row["dispatch_start_ns"] for row in records)) / 1e6,
              "exits": [row["exit"] for row in records], "sqlite_errors": diagnostics}
    (root / "commands.json").write_text(json.dumps(record, indent=2) + "\n")
    return record


def suite_threads():
    """Choose runner test threads from the job budget, test setting, or runner cores."""
    for name in ("BIOMCP_JOB_WORKERS", "RUST_TEST_THREADS"):
        raw = os.environ.get(name, "").strip()
        if raw:
            try:
                value = int(raw)
            except ValueError:
                raise ValueError(f"{name} must be a positive integer") from None
            if value < 1:
                raise ValueError(f"{name} must be a positive integer")
            return value
    return min(4, os.cpu_count() or 4)


def smoke(binary, runner, fixtures, version, server_args=("serve",), timeout=None, python=sys.executable, run_suite=True, installed_scope="full"):
    if installed_scope not in INSTALLED_SCOPES:
        raise ValueError(f"unsupported installed_scope: {installed_scope}")
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory).resolve()
        env = environment(root)
        binary = Path(binary).resolve()
        runner = Path(runner).resolve()
        fixtures = Path(fixtures).resolve()
        def command(args):
            result = subprocess.run([str(binary)] + args, env=env, cwd=root, capture_output=True, timeout=machine_wait(60))
            if result.returncode or result.stderr:
                raise ValueError("installed command failed: " + result.stdout.decode() + result.stderr.decode())
            return json.loads(result.stdout)
        checks = []
        phase("schema")
        require(command(["schema", SCHEMA_ID])["$id"] == SCHEMA_ID, "schema identity differs")
        checks.append("schemas")
        phase("help")
        require(command(["help"])["result"]["commands"], "help commands missing")
        checks.append("help")
        evidence = Path(os.environ.get("BIOMCP_EVIDENCE_DIR", Path.cwd() / "target/fixture-evidence"))
        evidence.mkdir(parents=True, exist_ok=True)
        first_open = Path(tempfile.mkdtemp(prefix="installed-cache-first-open-", dir=evidence))
        phase("concurrent-first-opens")
        # Only the synthetic release fixtures scale down. Installed qualification
        # and the first-open stress campaign exercise all eight contenders.
        workers = min(FIRST_OPEN_PROCESSES, int(os.environ.get("BIOMCP_TEST_FIRST_OPENS", FIRST_OPEN_PROCESSES)))
        opened = cache_first_opens(binary, first_open, workers)
        require(opened["empty_cache_before_release"] and opened["exits"] == [0] * workers,
                "installed concurrent first opens failed; retained evidence: " + str(first_open))
        require(any((first_open / "cache").rglob("*.sqlite")), "concurrent first opens did not create the cache")
        shutil.rmtree(first_open)
        checks.append("concurrent-first-opens")
        # The first tool call creates the ordinary cache; every emitted line,
        # including shutdown, must be a correlated JSON-RPC response.
        phase("stdio-mcp")
        tools = mcp_probe([str(binary)] + list(server_args), env, root, version)
        checks.extend(["version", "mcp-all-stdout"])
        require(any((root / "cache").rglob("*.sqlite")), "first tool call did not create the cache")
        checks.append("ordinary-cache-created")
        if not run_suite:
            phase("complete")
            return {"tools": tools, "checks": checks, "verification": "channel-smoke"}
        interpreter = shutil.which(python)
        require(interpreter is not None, "proof Python interpreter is unavailable: " + python)
        env.update(BIOMCP_TEST_EXECUTABLE=str(binary), BIOMCP_TEST_FIXTURES=str(fixtures),
                   BIOMCP_TEST_PYTHON=os.path.abspath(interpreter))
        if installed_scope == "os-smoke":
            env["BIOMCP_CASE_FILTERS"] = " ".join(OS_SMOKE_CASE_FILTERS)
            phase("os-smoke-cases")
            summary = case_suite([str(runner)], env, root, fixtures, timeout)
            require(summary["trials"] > 0, "os-smoke runner did not execute any trial")
            checks.append("os-smoke-cases")
            phase("complete")
            return {
                "tools": tools,
                "checks": checks,
                "verification": "os-smoke",
                "installed_scope": installed_scope,
                "case_filters": list(OS_SMOKE_CASE_FILTERS),
                **{key: value for key, value in summary.items() if key != "cases"},
            }
        env.pop("BIOMCP_CASE_FILTERS", None)
        tool = runner.with_name("tool-runner" + runner.suffix)
        phase("tool-proofs")
        case_suite([str(tool), "--proofs"], env, root, fixtures, timeout)
        checks.append("runner-proofs")
        phase("all-cases")
        summary = case_suite([str(runner)], env, root, fixtures, timeout)
        checks.append("all-cases-and-trials")
        phase("complete")
        return {"tools": tools, "checks": checks, "verification": "full-suite",
                "installed_scope": installed_scope, **summary}


def case_suite(command, env, root, fixtures, timeout=None, expected_filtered=None, threads=None):
    started = time.monotonic()
    try:
        workers = suite_threads() if threads is None else threads
        result = subprocess.run(command + ["--test-threads", str(workers)], env=env, cwd=root,
                                capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        raise ValueError(f"installed cases did not finish within the {timeout:.0f} second limit "
                         "set from the first channel") from None
    elapsed = time.monotonic() - started
    print(result.stdout, end="", flush=True)
    require(result.returncode == 0, "installed cases failed: " + result.stdout + result.stderr)
    counts = re.search(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out", result.stdout)
    filtered = 0 if expected_filtered is None else expected_filtered
    require(counts is not None and counts.group(2) == "0" and int(counts.group(5)) == filtered,
            "installed runner did not report the complete declared selection")
    if expected_filtered is not None:
        require(int(counts.group(1)) > 0, "container runner did not execute any proof")
    return {"cases": sum(1 for path in (fixtures / "cases").rglob("*") if path.suffix in (".yaml", ".yml")),
            "trials": int(counts.group(1)) + int(counts.group(3)),
            "elapsed_seconds": elapsed, "timeout_seconds": later_suite_timeout(elapsed)}


def mcp_probe(command, env, root, version, call_args=None):
    call_args = call_args or ["help"]
    frames = [
        {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "installed-gate", "version": "1"}}},
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/list"},
        {"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "call_tool", "arguments": {"name": "biomcp", "arguments": {"args": call_args}}}},
    ]
    result = subprocess.run(command, input="".join(json.dumps(f) + "\n" for f in frames), env=env, cwd=root, capture_output=True, text=True, timeout=machine_wait(60))
    replies = [json.loads(line) for line in result.stdout.splitlines()]
    require(result.returncode == 0 and not result.stderr, "MCP process failed: " + result.stderr)
    require(len(replies) == 3 and {r["id"] for r in replies} == {1, 2, 3}, "MCP response IDs differ")
    require(all(r["jsonrpc"] == "2.0" for r in replies), "MCP protocol differs")
    indexed = {r["id"]: r for r in replies}
    require(indexed[1]["result"]["serverInfo"]["version"] == version, "MCP version differs")
    require([tool["name"] for tool in indexed[2]["result"]["tools"]] == ["search_tools", "call_tool"],
            "MCP tool differs")

    reply = indexed[3]["result"]
    value = reply.get("structuredContent")
    if call_args == ["help"]:
        require(not reply.get("isError") and isinstance(value, dict) and value.get("result", {}).get("commands"),
                "installed plugin command did not return help commands")
    blocks = reply.get("content", [])
    require(reply.get("isError") is False and len(blocks) == 1 and blocks[0].get("type") == "text"
            and blocks[0].get("text"), "successful MCP reply lacks a text part")
    require(json.loads(blocks[0]["text"]) == value, "MCP text differs from structured content")
    return [tool["name"] for tool in indexed[2]["result"]["tools"]]
