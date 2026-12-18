"""Check source tool names and read candidate descriptions from tools/list."""
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

if __package__:
    from .test_wait import machine_wait
else:
    from test_wait import machine_wait


def declared(root):
    """Name the tools a plain `biomcp serve` lists: the compact catalog's source declarations."""
    discovery = (root / "crates/biomcp/src/mcp/discovery.rs").read_text()
    assembly = discovery.split("pub(super) fn tools(", 1)[1].split("pub(super) fn target(", 1)[0]
    search = discovery.split("fn search_tool()", 1)[1].split("pub(super) fn call(", 1)[0]
    entries = re.findall(r"\b(\w+_tool)\(", assembly)
    if entries != ["search_tool", "named_tool"] or not re.search(r"->\s*Vec<Value>\s*\{\s*vec!\[", assembly):
        raise ValueError("unrecognized server tool assembly")
    constants = dict(re.findall(r'const (\w+): &str = "([a-z][a-z0-9_-]*)";', discovery))
    names = []
    for source in (search, assembly):
        found = re.search(r'json!\(\{\s*"name"\s*:\s*(\w+)\s*,', source)
        if not found or found[1] not in constants:
            raise ValueError("unrecognized server tool declarations")
        names.append(constants[found[1]])
    if len(names) != len(set(names)):
        raise ValueError("server tool declarations are missing or duplicated")
    return sorted(names)


def check(root):
    names = [tool["name"] for tool in json.loads((root / "manifest.json").read_text())["tools"]]
    if sorted(names) != declared(root):
        raise ValueError("desktop manifest tools differ from server source declarations")


def check_read_only(root, tools):
    def claims_read_only(description):
        return re.search(r"\bread[-\s]?only\b", description, re.IGNORECASE)

    writes = {name for name, tool in tools.items()
              if tool["annotations"]["readOnlyHint"] is False}
    manifest = json.loads((root / "manifest.json").read_text())
    server = json.loads((root / "server.json").read_text())
    marketplace = ".claude-plugin/marketplace.json"
    plugins = json.loads((root / marketplace).read_text())["plugins"]
    packages = [("manifest.json", manifest), ("server.json", server)]
    packages += [(marketplace, plugin) for plugin in plugins]
    for filename, package in packages:
        if writes and claims_read_only(package["description"]):
            raise ValueError(f"{filename}: read-only description conflicts with tools {sorted(writes)}")
    for tool in manifest["tools"]:
        if tool["name"] in writes and claims_read_only(tool["description"]):
            raise ValueError(f"manifest.json: read-only description conflicts with tool {tool['name']}")


def candidate(binary):
    # Reuse the installed gate's isolated environment; tools/list makes no source calls.
    if __package__:
        from .smoke import environment
    else:
        from smoke import environment
    frames = [
        {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "bundle-producer", "version": "1"}}},
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/list"},
    ]
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory).resolve()
        result = subprocess.run([str(binary.resolve()), "serve"], input="".join(json.dumps(frame) + "\n" for frame in frames), cwd=root, env=environment(root), capture_output=True, text=True, timeout=machine_wait(60), check=True)
    replies = [json.loads(line) for line in result.stdout.splitlines()]
    if result.stderr or len(replies) != 2 or [reply.get("id") for reply in replies] != [1, 2]:
        raise ValueError("candidate tool discovery failed")
    return [{"name": tool["name"], "description": tool["description"]} for tool in replies[1]["result"]["tools"]]


def skill_guide(binary, output):
    # Staging has no binary to run, so keep the guide this candidate installs.
    if __package__:
        from .smoke import environment
    else:
        from smoke import environment
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory).resolve()
        subprocess.run([str(binary.resolve()), "skill", "install", "guide"], cwd=root, env=environment(root), stdin=subprocess.DEVNULL, capture_output=True, timeout=machine_wait(60), check=True)
        shutil.copy2(root / "guide/skills/biomcp/SKILL.md", output / "SKILL.md")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    args = parser.parse_args()
    try:
        check(args.root)
    except (ValueError, KeyError, IndexError, OSError) as error:
        parser.exit(1, str(error) + "\n")
    print("Desktop manifest tools match server source declarations")
