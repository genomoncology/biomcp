"""Run the MCP interop stage with pre-installed or pre-cached Node (zero live downloads)."""

import hashlib
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

import npm_sync

NODE_ENGINE_RANGE = "^22.23.4 || ^24.22.1 || >=26.12.1"
UV_STAMP = ".biomcp-uv.sha256"


def parse_node_version(text):
    match = re.match(r"^v?(\d+)\.(\d+)\.(\d+)\b", text.strip())
    if not match:
        return None
    return tuple(int(part) for part in match.groups())


def supported_node_version(version):
    """Match tests/interop/package-lock.json's Node engine range."""
    if version is None:
        return False
    major = version[0]
    return (
        (major == 22 and version >= (22, 23, 4))
        or (major == 24 and version >= (24, 22, 1))
        or version >= (26, 12, 1)
    )


def node_version_text(candidate):
    path = Path(candidate)
    if not path.is_file():
        return None
    try:
        result = subprocess.run([str(path), "--version"], capture_output=True, text=True, check=False)
    except OSError:
        return None
    if result.returncode != 0:
        return None
    return result.stdout.strip()


def probe_node(candidate):
    path = Path(candidate)
    version_text = node_version_text(path)
    if not version_text or not supported_node_version(parse_node_version(version_text)):
        return None
    sibling_npm = path.parent / "npm"
    npm_path = sibling_npm if sibling_npm.exists() else shutil.which("npm")
    if not npm_path:
        return None
    return path, Path(npm_path), version_text


def cache_root():
    if override := os.environ.get("BIOMCP_NODE_CACHE_DIR", "").strip():
        return Path(override)
    if xdg := os.environ.get("XDG_CACHE_HOME", "").strip():
        return Path(xdg) / "biomcp" / "node"
    return Path.home() / ".cache" / "biomcp" / "node"


def platform_target():
    machine = platform.machine()
    arch = {"aarch64": "arm64", "x86_64": "x64"}.get(machine, machine)
    return f"{platform.system().lower()}-{arch}"


def find_cached_node(cache_dir=None):
    """Find a pre-cached supported Node installation without making network calls."""
    root = Path(cache_dir) if cache_dir is not None else cache_root()
    if not root.is_dir():
        return None
    target = platform_target()
    candidates = []
    for entry in root.glob(f"node-v*-{target}"):
        node = entry / "bin" / "node"
        found = probe_node(node)
        if found:
            parsed = parse_node_version(found[2]) or (0, 0, 0)
            candidates.append((parsed, found))
    if not candidates:
        return None
    candidates.sort(key=lambda item: item[0], reverse=True)
    node, npm, version_text = candidates[0][1]
    print(f"MCP interop using cached Node {version_text} ({node})", flush=True)
    return node, npm


def resolve_node():
    if explicit := os.environ.get("BIOMCP_INTEROP_NODE", "").strip():
        found = probe_node(explicit)
        if not found:
            detected = node_version_text(explicit)
            detail = f" (version {detected})" if detected else ""
            raise SystemExit(
                f"BIOMCP_INTEROP_NODE={explicit}{detail} is not a supported Node runtime with npm; "
                f"requires Node {NODE_ENGINE_RANGE}"
            )
        node, npm, version_text = found
        print(f"MCP interop using pre-installed Node {version_text} ({node})", flush=True)
        return node, npm

    system_detail = "node not found on PATH"
    if system_node := shutil.which("node"):
        if found := probe_node(system_node):
            node, npm, version_text = found
            print(f"MCP interop using pre-installed Node {version_text} ({node})", flush=True)
            return node, npm
        detected = node_version_text(system_node)
        system_detail = f"PATH node {system_node} is {detected or 'unusable'}"

    if cached := find_cached_node():
        return cached

    raise SystemExit(
        f"MCP interop requires pre-installed or cached Node {NODE_ENGINE_RANGE} with npm "
        f"({system_detail}; cache {cache_root()} has no compatible Node). "
        "Live downloads from nodejs.org are disabled; install the pinned Node from "
        "release/toolchain.json, set BIOMCP_INTEROP_NODE, or pre-populate BIOMCP_NODE_CACHE_DIR."
    )


def sync_uv(project):
    lockfile = project / "uv.lock"
    lock_sha = hashlib.sha256(lockfile.read_bytes()).hexdigest()
    expected = f"{lock_sha}\n{sys.executable}\n"
    venv = project / ".venv"
    stamp = venv / UV_STAMP
    if venv.is_dir() and stamp.is_file():
        try:
            if stamp.read_text(encoding="utf-8") == expected:
                print(f"MCP interop reusing {project}/.venv ({lock_sha[:12]})", flush=True)
                return False
        except OSError:
            pass
    offline = subprocess.run(["uv", "sync", "--project", project, "--locked", "--offline", "--python", sys.executable])
    if offline.returncode != 0:
        subprocess.run(["uv", "sync", "--project", project, "--locked", "--python", sys.executable], check=True)
    if venv.is_dir():
        stamp.write_text(expected, encoding="utf-8")
    return True


def main(binary):
    project = Path("tests/interop")
    node, npm = resolve_node()
    npm_sync.sync(project, node=node, npm=npm, ignore_scripts=True, required=("node_modules/.bin/mcp-inspector",))
    sync_uv(project)
    subprocess.run(["uv", "run", "--project", project, "--locked", "--offline", "--no-sync",
                    "python", project / "check.py", binary, node], check=True)


if __name__ == "__main__":
    main(sys.argv[1])
