"""Check installed discovery and measure every public command against an installed baseline."""
import argparse
import hashlib
import json
import os
import re
import shlex
from pathlib import Path
import shutil
import subprocess
import tempfile
import urllib.request

import sys

from configuration_examples import DOCUMENT as MCP_REFERENCE

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from release.test_wait import machine_wait


def require(condition, reason):
    # A bare assert prints no reason and disappears under python -O.
    if not condition:
        raise SystemExit(f"front map check failed: {reason}")


def run(binary, args, env):
    result = subprocess.run([str(binary), *args], env=env, capture_output=True, text=True, timeout=machine_wait(30))
    require(result.returncode == 0, f"{args} exited {result.returncode}: {result.stderr or result.stdout}")
    return result.stdout


def discover(binary, env):
    pending = [tuple(row.get("command", [])) for row in
               json.loads(run(binary, ["help"], env))["result"]["commands"]]
    visited, leaves = set(), set()
    while pending:
        path = pending.pop()
        if not path or path in visited:
            continue
        visited.add(path)
        output = json.loads(run(binary, ["help", *path], env))
        children = [tuple(row.get("command", [])) for row in output["result"].get("commands", [])]
        deeper = [child for child in children if child[:len(path)] == path and len(child) > len(path)]
        if deeper:
            pending.extend(deeper)
        else:
            leaves.add(path)
    return leaves


DOCS_BASE_GUIDANCE = "Resolve docs_url against https://biomcp.org/reference/commands/."

# A plain server serves the compact typed catalog (1569); every other form is asked for.
FIRST_READ_MODES = {"single": ["--tool-mode", "single"], "typed": ["--catalog", "full"],
                    "hosted": ["--hosted", "--catalog", "full"],
                    "hosted-single": ["--hosted", "--tool-mode", "single"], "typed-compact": []}
CATALOG_BUDGET_META = "biomcp/catalogBudget"
# What every connection reads first, in characters, as measured on main 4f4414616 for ticket 0836. The skill
# is re-read every turn (sdlc/records/2026-11-11-token-gap-root-cause.md), so first-read text costs tokens.
# Ticket 0905 gives each ceiling 5% room over that measured base, rounded up, because a new source or
# option must be able to name itself without trimming someone else's words. Growth inside the room needs
# no ask; growth past it needs a PM ruling. The server's full command map and worked examples stay out of
# the first read and are served on request; the skill carries only a short command map (0922).
FIRST_READ_MEASURED = {"single": 3669, "typed": 2009, "hosted": 1996, "hosted-single": 2518, "skill": 5557}
FIRST_READ_ROOM_PERCENT = 5
FIRST_READ_CEILINGS = {mode: -(-size * (100 + FIRST_READ_ROOM_PERCENT) // 100)
                       for mode, size in FIRST_READ_MEASURED.items()}


def hosted_replies(binary, flags, env, frames):
    """Hosted mode serves only HTTP: start a loopback server, post each request, then stop it.
    The academic use header lists every source, as the measured hosted base did."""
    process = subprocess.Popen([str(binary), "serve", "--http", "127.0.0.1:0", *flags], env=env,
                               stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                               stderr=subprocess.PIPE, text=True)
    try:
        line = process.stderr.readline()
        ready = json.loads(line) if line.startswith("{") else {}
        require("listening" in ready, f"hosted serve did not start: {line}")
        # A proxy from the environment must never carry loopback requests.
        opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        replies = {}
        for frame in frames:
            if "id" not in frame:
                continue
            request = urllib.request.Request(
                f"http://{ready['listening']}/mcp", data=json.dumps(frame).encode(), method="POST",
                headers={"Content-Type": "application/json", "Accept": "application/json, text/event-stream",
                         "MCP-Protocol-Version": "2025-11-25", "x-biomcp-use": "academic"})
            with opener.open(request, timeout=machine_wait(60)) as response:
                body = response.read().decode()
            data = [row[5:] for row in body.splitlines() if row.startswith("data:")]
            replies[frame["id"]] = json.loads(data[-1] if data else body)
        return replies
    finally:
        process.terminate()
        process.wait(timeout=machine_wait(30))


def check_configuration_catalog(root, tools, size, ceiling):
    guide = (root / MCP_REFERENCE).read_text()
    section = re.search(r"^## Tool modes\n(.*?)(?=^## |\Z)", guide, re.M | re.S)
    require(section, "MCP reference lacks the tool modes section")
    documented = {name: set(re.findall(r"`([a-z_]+)`", actions)) for name, actions in
                  re.findall(r"^\| `([a-z_]+)` \|[^|]*\|([^|]*)\|", section[1], re.M)}
    problems = []
    for tool in tools:
        properties = tool["inputSchema"]["properties"]
        name = tool["name"]
        if "action" not in properties or name == "saved":
            continue
        served = set(properties) - {"action", "fields"}
        listed = documented.pop(name, set())
        if served != listed:
            problems.append(f"{name} actions in the MCP reference: missing {sorted(served - listed)}, "
                            f"extra {sorted(listed - served)}")
    if documented:
        problems.append(f"unknown entity tools in the MCP reference: {sorted(documented)}")
    if size > ceiling:
        problems.append(f"full typed catalog is {size:,} bytes, over the {ceiling:,}-byte ceiling")
    require(not problems, "\n".join(problems))


def first_read_frames(*, catalog_budget=False):
    params = {"_meta": {CATALOG_BUDGET_META: True}} if catalog_budget else {}
    return [{"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-11-25", "capabilities": {},
        "clientInfo": {"name": "first-read-size", "version": "1"}}},
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": params}]


def catalog_ceiling(result):
    ceiling = result.get("_meta", {}).get(CATALOG_BUDGET_META, {}).get("definitionBytes")
    require(type(ceiling) is int and ceiling > 0, "typed tools/list did not report a positive byte ceiling")
    return ceiling


def stdio_replies(binary, flags, env, frames):
    process = subprocess.run([str(binary), "serve", "--offline", *flags],
                             input="".join(json.dumps(frame) + "\n" for frame in frames),
                             env=env, capture_output=True, text=True, encoding="utf-8", timeout=machine_wait(60))
    require(process.returncode == 0, f"serve {flags} failed: {process.stderr}")
    replies = {reply.get("id"): reply for reply in map(json.loads, process.stdout.splitlines())}
    require("result" in replies.get(2, {}), f"serve {flags} did not list tools: {replies.get(2)}")
    return replies


def first_read_sizes(binary, env, repo):
    """Measure what every connection loads: initialize instructions and the tools list."""
    sizes = {}
    for mode, flags in FIRST_READ_MODES.items():
        frames = first_read_frames(catalog_budget=mode == "typed")
        if mode == "typed-compact":
            frames.extend(
                {"jsonrpc": "2.0", "id": index, "method": "tools/call",
                 "params": {"name": "search_tools", "arguments": arguments}}
                for index, arguments in ((3, {"query": "trials near a city"}), (4, {"name": "trial"}))
            )
        if "--hosted" in flags:
            replies = hosted_replies(binary, ["--offline", *flags], env, frames)
        else:
            replies = stdio_replies(binary, flags, env, frames)
        instructions = replies[1]["result"]["instructions"]
        require(DOCS_BASE_GUIDANCE in instructions, f"{mode} instructions omit the docs_url base")
        catalog = replies[2]["result"]
        tools = catalog["tools"]
        row = {"instructions_characters": len(instructions), "instructions_bytes": len(instructions.encode()),
               "tools_bytes": compact_bytes(tools), "tools": len(tools)}
        if mode == "typed":
            check_configuration_catalog(repo, tools, row["tools_bytes"], catalog_ceiling(catalog))
        row["first_call_bytes"] = row["instructions_bytes"] + row["tools_bytes"]
        if mode == "typed-compact":
            for index, field in ((3, "discovery_summary_bytes"), (4, "discovery_definition_bytes")):
                require("structuredContent" in replies[index].get("result", {}),
                        f"{mode} discovery failed: {replies[index]}")
                row[field] = compact_bytes(replies[index]["result"]["structuredContent"])
                row["first_call_bytes"] += row[field]
        sizes[mode] = row
        ceiling = FIRST_READ_CEILINGS["typed" if mode == "typed-compact" else mode]
        require(len(instructions) <= ceiling,
                f"{mode} instructions are {len(instructions)} characters, over the ceiling of {ceiling}")
        require(all(word in instructions for word in ("questions", "examples")),
                f"{mode} instructions do not name help questions and help examples")
    return sizes


def compact_bytes(value):
    return len(json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode())


def use_cases():
    """Yield each use case's name, first command and documented typed call."""
    for path in sorted((Path(__file__).resolve().parents[1] / "skills/use-cases").glob("[0-9]*.md")):
        text = path.read_text()
        command = re.search(r"```sh\nbiomcp (.*)\n", text)
        typed = re.findall(r"^Typed tool: `([a-z_]+)` `(\{.*\})`\.$", text, re.M)
        require(command and len(typed) == 1, f"{path.name} lacks a first command or one typed tool line")
        yield path.stem.split("-", 1)[1], command[1], typed[0][0], json.loads(typed[0][1])


def recorded_runs():
    cases = Path(__file__).resolve().parents[1] / "tests/cases"
    recorded = set()
    for path in cases.rglob("*.yaml"):
        try:  # most cases are JSON; the few written as YAML hold no worked example
            steps = json.loads(path.read_text()).get("steps", [])
        except ValueError:
            continue
        recorded.update(json.dumps(step.get("run")) for step in steps if isinstance(step, dict))
    return recorded


def topic(binary, env, *path):
    return json.loads(run(binary, ["help", *path], env))["result"]["commands"][0]["description"]


EXAMPLE_LINE = re.compile(r"^- .* \(([a-z-]+)\): biomcp (.*) \| ([a-z_]+) (\{.*\})$")


def check_on_request(binary, env, front):
    """The map and examples are served on request. The server derives each typed call from the
    command through the grammar and the typed catalog, so a match proves parse and schema fit."""
    questions = topic(binary, env, "questions")
    rows = front.split("\nSources/components:", 1)[0].splitlines()
    for row in rows:
        for command in row.split(";", 1)[0].split(","):
            require(f"{command} (" in questions or f"{command})" in questions or f"{command}," in questions,
                    f"help questions lacks {command}")
    served = {}
    for line in topic(binary, env, "examples").splitlines():
        match = EXAMPLE_LINE.match(line)
        require(match, f"help examples line has no typed call: {line}")
        served[match[1]] = (match[2], match[3], json.loads(match[4]))
    recorded = recorded_runs()
    for name, command, tool, call in use_cases():
        require(json.dumps(shlex.split(command)) in recorded, f"{name}: example is no recorded case step: {command}")
        require(served.get(name) == (command, tool, call),
                f"{name}: help examples serve {served.get(name)}, the use case documents {(command, tool, call)}")
        page = topic(binary, env, tool.replace("_", "-"))
        require(page.startswith(f"{tool} (") and f"({name})" in page, f"help {tool} lacks its question or {name}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--catalog-size", action="store_true", help="print the full typed tools/list byte count")
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--mcp-baseline", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--revision")
    parser.add_argument("--baseline-revision")
    parser.add_argument("--baseline-sha256")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as scratch:
        root = Path(scratch)
        env = {key: value for key, value in os.environ.items()
               if key in {"PATH", "SystemRoot", "WINDIR", "TMPDIR", "TEMP", "TMP"}}
        env.update(HOME=str(root), XDG_CONFIG_HOME=str(root / "config"),
                   XDG_CACHE_HOME=str(root / "cache"), APPDATA=str(root / "config"))
        if args.catalog_size:
            replies = stdio_replies(args.binary.resolve(), FIRST_READ_MODES["typed"], env,
                                    first_read_frames(catalog_budget=True))
            catalog = replies[2]["result"]
            print(f"{compact_bytes(catalog['tools'])} bytes ({catalog_ceiling(catalog)}-byte ceiling)")
            return
        args.output = args.output or root / "proof"
        args.output.mkdir(parents=True, exist_ok=True)
        binary = root / "bin" / "biomcp"
        binary.parent.mkdir()
        shutil.copy2(args.binary, binary)
        help_reply = run(binary, ["help"], env)
        front = json.loads(help_reply)["result"]["commands"][0]["description"]
        require(run(binary, ["--format", "md", "help"], env).startswith(front + "\n\n"),
                "Markdown help does not open with the front map")
        limit = int(os.environ.get("BIOMCP_FRONT_MAP_CHARACTER_LIMIT", 4000))
        require(len(front) <= limit, f"front map is {len(front)} characters, over the limit of {limit}")
        require("--" not in front, "front map names a flag, and it must name commands only")
        rendered = run(binary, ["skill", "render"], env)
        # 0922: the skill carries its own short command map and sends agents to help only when stuck,
        # because overview help pages read up front cost about 43% of help tokens in persona runs.
        require(len(rendered) <= FIRST_READ_CEILINGS["skill"], "skill grew past its ceiling")
        require("Run the command first." in rendered, "skill no longer tells agents to run the command first")
        require(DOCS_BASE_GUIDANCE in rendered, "skill omits the docs_url base")
        for page in ("help questions", "help examples", "`biomcp help`:"):
            require(page not in rendered, f"skill sends agents to the overview page {page!r}")
        skill_words = set(re.findall(r"[a-z][a-z-]*", rendered))
        for group in ("search", "get", "author", "cell-line", "protein", "pathway", "article", "trial", "variant"):
            listed = json.loads(run(binary, ["help", group], env))["result"].get("commands", [])
            names = {tuple(row.get("command", []))[1] for row in listed
                     if len(row.get("command", [])) == 2 and row["command"][0] == group}
            require(names, f"help {group} lists no commands")
            missing = sorted(names - skill_words)
            require(not missing, f"skill command map lacks {group} {', '.join(missing)}")
        check_on_request(binary, env, front)
        source_help = json.loads(run(binary, ["help", "sources"], env))["result"]["commands"][0]["description"]
        require(source_help.startswith("Services:") and "Components:" in source_help,
                "help sources lacks its Services and Components lists")
        trial_help = json.loads(run(binary, ["help", "search", "trial"], env))["result"]["commands"][0]
        country = next((argument for argument in trial_help["arguments"] if argument["name"] == "--country"), None)
        require(country is not None, "search trial help has no --country argument")
        require("Exact ClinicalTrials.gov country label" in country["description"],
                "search trial --country help lost its label description")
        require("biomcp schema " in country["description"], "search trial --country help names no schema to read")
        schema_id = country["description"].rsplit("biomcp schema ", 1)[1].rstrip(".")
        query_schema = json.loads(run(binary, ["schema", schema_id], env))
        complete_choices = query_schema["properties"]["country"]["items"]["enum"]
        require(f"{len(complete_choices)} allowed values " in country["description"],
                f"search trial --country help does not state its {len(complete_choices)} allowed values")
        require("United States" in complete_choices, "country schema lacks United States")
        install = root / "installed"
        run(binary, ["skill", "install", str(install)], env)
        skill = (install / "skills/biomcp/SKILL.md").read_text()
        require(skill.split("\n---\n", 1)[1].lstrip() == rendered, "installed skill differs from the rendered one")
        request = {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-11-25", "capabilities": {},
            "clientInfo": {"name": "front-map-proof", "version": "1"}}}
        process = subprocess.run([str(binary), "serve", *FIRST_READ_MODES["single"]], input=json.dumps(request) + "\n",
                                 env=env, capture_output=True, text=True, timeout=machine_wait(30))
        require(process.returncode == 0 and not process.stderr, f"serve failed: {process.stderr}")
        reply = json.loads(process.stdout.splitlines()[0])
        guidance = f"Choices ignore case. Replies use listed spelling.\n{DOCS_BASE_GUIDANCE}"
        instructions, guide_call = reply["result"]["instructions"].rsplit("\n", 1)
        require(instructions == front + "\n" + guidance
                and 'biomcp {"args":["help","skill","render"]}' in guide_call,
                "server instructions differ from the front map, guidance and guide call")
        repo = Path(__file__).resolve().parents[1]
        sizes = first_read_sizes(binary, env, repo)
        sizes["skill_characters"] = len(rendered)
        (args.output / "first-read-sizes.json").write_text(json.dumps(sizes, indent=2) + "\n")
        print(json.dumps({"first_read": sizes}))
        (args.output / "help.json").write_text(help_reply)
        (args.output / "front-map.txt").write_text(front)
        (args.output / "initialize.json").write_text(process.stdout)
        version = run(binary, ["version", "--verbose"], env)
        require(not args.revision or args.revision in version, f"binary is not {args.revision}: {version}")
        (args.output / "version.txt").write_text(version)
        (args.output / "SKILL.md").write_text(skill)
        retained = args.output / "installed/bin/biomcp"
        retained.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, retained)
        if args.mcp_baseline:
            mcp_measurements = {}
            for label, executable in (("before", args.mcp_baseline), ("after", binary)):
                frame = {"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {"_meta": {
                    "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                    "io.modelcontextprotocol/clientCapabilities": {}}}}
                process = subprocess.run([str(executable), "serve", "--offline", *FIRST_READ_MODES["single"]],
                                         input=json.dumps(frame) + "\n",
                                         env=env, capture_output=True, text=True, timeout=machine_wait(30))
                require(process.returncode == 0 and not process.stderr, f"{label} serve failed: {process.stderr}")
                tools = json.loads(process.stdout)["result"]["tools"]
                (args.output / f"mcp-{label}.json").write_text(process.stdout)
                tool = next((tool for tool in tools if tool["name"] == "biomcp"), None)
                require(tool is not None, f"{label} tools/list has no biomcp tool")
                mcp_measurements[label] = {}
                for field in ("description", "inputSchema", "outputSchema"):
                    value = tool[field] if field == "description" else json.dumps(tool[field], ensure_ascii=False, separators=(",", ":"))
                    mcp_measurements[label][field] = {"bytes": len(value.encode()), "characters": len(value)}
            (args.output / "mcp-sizes.json").write_text(json.dumps(mcp_measurements, indent=2) + "\n")
            print(json.dumps({"mcp_sizes": mcp_measurements}))
        raw = args.output / "help"
        raw.mkdir(exist_ok=True)
        measurements = []
        inventory = {}
        if args.baseline:
            current_paths, baseline_paths = discover(binary, env), discover(args.baseline, env)
            inventory = {"candidate": sorted(current_paths), "baseline": sorted(baseline_paths),
                         "added_help_topics": sorted(current_paths - baseline_paths),
                         "removed": sorted(baseline_paths - current_paths)}
            require(not inventory["removed"], f"commands left help: {inventory['removed']}")
            require(all(path[0] == "help" for path in inventory["added_help_topics"]),
                    f"new paths outside help: {inventory['added_help_topics']}")
            baseline_version = run(args.baseline, ["version", "--verbose"], env)
            require(not args.baseline_revision or args.baseline_revision in baseline_version,
                    f"baseline is not {args.baseline_revision}: {baseline_version}")
            (args.output / "baseline-version.txt").write_text(baseline_version)
        else:
            current_paths, baseline_paths = set(), set()
        for path in sorted(current_paths | baseline_paths):
            for fmt in ("json", "md"):
                command = ["--format", fmt, "help", *path]
                current = run(binary, command, env)
                name = "-".join(path) + "." + fmt
                (raw / ("candidate-" + name)).write_text(current)
                record = {"command": list(path), "format": fmt, "characters": len(current)}
                if path in baseline_paths:
                    baseline = run(args.baseline, command, env)
                    record["baseline_characters"] = len(baseline)
                    (raw / ("baseline-" + name)).write_text(baseline)
                measurements.append(record)
        report = {"binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
                  "map_characters": len(front), "map_bytes": len(front.encode()),
                  "inventory": inventory, "measurements": measurements}
        if args.baseline:
            report["baseline_sha256"] = hashlib.sha256(args.baseline.read_bytes()).hexdigest()
            require(not args.baseline_sha256 or args.baseline_sha256 == report["baseline_sha256"],
                    f"baseline hash is {report['baseline_sha256']}, not {args.baseline_sha256}")
            for fmt in ("json", "md"):
                rows = [row for row in measurements if row["format"] == fmt]
                before = max(row["baseline_characters"] for row in rows if "baseline_characters" in row)
                after = max(row["characters"] for row in rows)
                report[fmt] = {"longest_before": before, "longest_after": after, "reduction": 1 - after / before}
        (args.output / "proof.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({key: value for key, value in report.items() if key not in {"measurements", "inventory"}}))
        if args.baseline:
            for fmt in ("json", "md"):
                require(report[fmt]["reduction"] >= 0.40, f"{fmt} help shrank less than 40%: {report[fmt]}")


if __name__ == "__main__":
    main()
