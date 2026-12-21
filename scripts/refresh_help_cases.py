"""Report offline CLI help sizes for review without editing case expectations."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from release.smoke import environment


def report(root, binary, env):
    commands = set()
    for path in (root / "tests/cases").rglob("*.yaml"):
        try:
            case = json.loads(path.read_text())
        except ValueError:
            continue  # This report covers JSON-form cases.
        for step in case.get("steps", []):
            command = step.get("run")
            if command and command[0] == "help" and step.get("exit", 0) == 0:
                commands.add(tuple(command))
    for command in sorted(commands):
        raw = subprocess.check_output([binary, "--offline", *command], env=env)
        print(f"{len(raw):6} bytes  {' '.join(command)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="help-measure-") as scratch:
        report(Path.cwd(), str(args.binary.resolve()), environment(scratch))


if __name__ == "__main__":
    main()
