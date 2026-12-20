"""Forward the old entry point to the native command installed by biomcp-cli."""
from importlib.metadata import PackageNotFoundError, distribution
import os
from pathlib import Path
import subprocess
import sys


def main():
    name = "biomcp-cli.exe" if os.name == "nt" else "biomcp-cli"
    binary = Path(sys.argv[0]).absolute().with_name(name)
    if not binary.is_file():
        # uv run can expose only the requested script in a temporary bin folder.
        # Locate the installed dependency's own executable without searching PATH.
        try:
            files = distribution("biomcp-cli").files or ()
        except PackageNotFoundError:
            files = ()
        binary = next((p.locate() for p in files if p.name == name), binary)
    command = [str(binary), *sys.argv[1:]]
    try:
        if os.name == "nt":
            # Windows has no exec: the client would see this process end while the server ran on.
            sys.exit(subprocess.call(command))
        os.execv(binary, command)
    except FileNotFoundError:
        sys.exit("biomcp-cli is missing. Reinstall biomcp-python to restore it.")
