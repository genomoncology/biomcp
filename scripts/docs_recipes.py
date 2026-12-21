"""Generate short output excerpts from the README cases and their recorded replies."""

import argparse
import json
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from release.smoke import environment  # noqa: E402
from release.test_wait import machine_wait  # noqa: E402


def excerpt(case_name, stdout):
    if case_name == "version":
        return "text", stdout.strip()
    reply = json.loads(stdout)
    if reply["status"] != "complete":
        raise ValueError(f"{case_name} replay returned {reply['status']}, expected complete")

    first = reply["result"]["items"][0]
    if case_name == "gene":
        gene = first["answer"]["gene"]
        return "json", json.dumps({key: gene[key] for key in ("symbol", "hgnc_id")}, indent=2)

    field = {"article": "pmid", "trial": "nct_id"}[case_name]
    return "json", json.dumps({"total": reply["page"]["total"], field: first[field]}, indent=2)


def render(binary):
    parts = [
        "# Worked commands",
        "Generated with `make docs-generate`. The documentation check replays the same cases "
        "through the CLI and MCP. Each excerpt shows selected fields from a recorded reply. "
        "Live replies can differ.",
    ]
    for name in ("version", "gene", "article", "trial"):
        case = json.loads((ROOT / "tests/cases/readme" / f"{name}.yaml").read_text())
        parts.append(f"## {case['story']}")
        with tempfile.TemporaryDirectory(prefix="biomcp-docs-") as tmp:
            path = Path(tmp)
            env = environment(path)
            config = path / "config.json"
            config.write_text(json.dumps(case.get("config", {})))
            for step in case["steps"]:
                command = [binary, "--config", config]
                if replay := case.get("replay"):
                    command.extend(["--replay", ROOT / "tests/replies" / replay])
                command.extend(step["run"])
                run = subprocess.run(command, env=env, capture_output=True, text=True,
                                     timeout=machine_wait(60), check=False)
                if run.returncode:
                    raise ValueError(f"{name} replay exited {run.returncode}")
                language, output = excerpt(name, run.stdout)
                parts.append(f"```sh\n{shlex.join(['biomcp', *step['run']])}\n```")
                parts.append(f"```{language}\n{output}\n```")
    return "\n\n".join(parts) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    file = ROOT / "docs/recipes.md"
    expected = render(args.binary.resolve(strict=True))
    if args.write:
        file.write_text(expected)
    elif file.read_text() != expected:
        parser.exit(1, "docs/recipes.md: run make docs-generate\n")


if __name__ == "__main__":
    main()
