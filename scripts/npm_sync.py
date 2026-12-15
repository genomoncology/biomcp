"""Install and cache npm dependencies keyed on lockfile, platform, Node version, and install mode."""

import argparse
from contextlib import contextmanager
import hashlib
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tempfile

try:
    import fcntl
except ImportError:  # pragma: no cover - non-POSIX fallback
    fcntl = None

STAMP_NAME = ".biomcp-lock.sha256"


def lockfile_sha256(project):
    lockfile = Path(project) / "package-lock.json"
    return hashlib.sha256(lockfile.read_bytes()).hexdigest()


def platform_target():
    machine = platform.machine()
    arch = {"aarch64": "arm64", "x86_64": "x64"}.get(machine, machine)
    return f"{platform.system().lower()}-{arch}"


def build_env(node=None):
    env = dict(os.environ)
    if node is not None:
        node_dir = str(Path(node).parent)
        env["PATH"] = node_dir + os.pathsep + env.get("PATH", "")
    return env


def detect_node_version(node=None, env=None):
    candidate = str(node) if node is not None else shutil.which("node", path=(env or os.environ).get("PATH"))
    if not candidate:
        return "none"
    try:
        result = subprocess.run([candidate, "--version"], capture_output=True, text=True, check=False)
    except OSError:
        return "none"
    return result.stdout.strip() if result.returncode == 0 and result.stdout.strip() else "none"


def make_stamp(lock_sha, node_version, ignore_scripts):
    return (
        f"lock={lock_sha}\n"
        f"platform={platform_target()}\n"
        f"node={node_version}\n"
        f"ignore_scripts={int(bool(ignore_scripts))}\n"
    )


def stamp_key(stamp_text):
    return hashlib.sha256(stamp_text.encode("utf-8")).hexdigest()


def cache_root():
    override = os.environ.get("BIOMCP_NPM_CACHE_DIR", "").strip()
    if override.lower() in ("off", "0", "false", "none"):
        return None
    if override:
        return Path(override)
    if xdg := os.environ.get("XDG_CACHE_HOME", "").strip():
        return Path(xdg) / "biomcp" / "npm-modules"
    return Path.home() / ".cache" / "biomcp" / "npm-modules"


def is_synced(project, expected_stamp, required=()):
    root = Path(project)
    modules = root / "node_modules"
    stamp = modules / STAMP_NAME
    if not modules.is_dir() or not stamp.is_file():
        return False
    try:
        actual = stamp.read_text(encoding="utf-8")
    except OSError:
        return False
    if actual != expected_stamp:
        return False
    return all((root / rel).exists() for rel in required)


@contextmanager
def file_lock(path):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a+", encoding="utf-8") as handle:
        if fcntl is not None:
            fcntl.flock(handle.fileno(), fcntl.LOCK_EX)
        try:
            yield
        finally:
            if fcntl is not None:
                fcntl.flock(handle.fileno(), fcntl.LOCK_UN)


def clone_tree(source, destination):
    """Copy a cached node_modules tree into an isolated destination using CoW clones when supported."""
    system = platform.system()
    if system == "Darwin":
        result = subprocess.run(["cp", "-R", "-c", str(source), str(destination)],
                                capture_output=True, text=True, check=False)
        if result.returncode == 0:
            return
        shutil.rmtree(destination, ignore_errors=True)
    elif system == "Linux":
        result = subprocess.run(["cp", "-a", "--reflink=auto", str(source), str(destination)],
                                capture_output=True, text=True, check=False)
        if result.returncode == 0:
            return
        shutil.rmtree(destination, ignore_errors=True)
    shutil.copytree(source, destination, symlinks=True)


def run_npm_ci(cwd, *, npm_cmd, env, ignore_scripts, expected_stamp, required):
    command = [npm_cmd, "ci", "--no-audit", "--no-fund", "--prefer-offline"]
    if ignore_scripts:
        command.append("--ignore-scripts")
    subprocess.run(command, cwd=cwd, env=env, check=True)
    modules = Path(cwd) / "node_modules"
    if not modules.is_dir():
        raise RuntimeError(f"npm ci did not produce {modules}")
    missing = [rel for rel in required if not (Path(cwd) / rel).exists()]
    if missing:
        raise RuntimeError(f"npm ci missing required path(s) in {cwd}: {', '.join(missing)}")
    (modules / STAMP_NAME).write_text(expected_stamp, encoding="utf-8")


def replace_modules(project, cached_modules):
    root = Path(project)
    target = root / "node_modules"
    with tempfile.TemporaryDirectory(prefix=".node_modules-clone-", dir=root) as scratch:
        staged = Path(scratch) / "node_modules"
        clone_tree(cached_modules, staged)
        if target.is_symlink() or target.is_file():
            target.unlink()
        elif target.is_dir():
            shutil.rmtree(target)
        os.replace(staged, target)


def sync(project, *, node=None, npm=None, ignore_scripts=False, required=()):
    """Ensure project/node_modules matches lockfile, platform, Node version, and flags."""
    root = Path(project)
    env = build_env(node)
    lock_sha = lockfile_sha256(root)
    node_version = detect_node_version(node=node, env=env)
    expected_stamp = make_stamp(lock_sha, node_version, ignore_scripts)
    key = stamp_key(expected_stamp)

    if is_synced(root, expected_stamp, required):
        print(f"npm-sync: reusing {root}/node_modules ({key[:12]})", flush=True)
        return False

    npm_cmd = str(npm) if npm is not None else (shutil.which("npm", path=env.get("PATH")) or "npm")
    cache_dir = cache_root()
    if cache_dir is None or not (root / "package.json").is_file():
        run_npm_ci(root, npm_cmd=npm_cmd, env=env, ignore_scripts=ignore_scripts,
                   expected_stamp=expected_stamp, required=required)
        print(f"npm-sync: installed {root}/node_modules ({key[:12]})", flush=True)
        return True

    entry = cache_dir / key
    with file_lock(cache_dir / f"{key}.lock"):
        installed = False
        if not is_synced(entry, expected_stamp, required):
            with tempfile.TemporaryDirectory(prefix=f".stage-{key[:12]}-", dir=cache_dir) as scratch:
                staging = Path(scratch) / "work"
                staging.mkdir()
                for name in ("package.json", "package-lock.json", ".npmrc"):
                    src = root / name
                    if src.is_file():
                        shutil.copy2(src, staging / name)
                run_npm_ci(staging, npm_cmd=npm_cmd, env=env, ignore_scripts=ignore_scripts,
                           expected_stamp=expected_stamp, required=required)
                published = Path(scratch) / "entry"
                published.mkdir()
                os.replace(staging / "node_modules", published / "node_modules")
                if entry.exists():
                    shutil.rmtree(entry)
                os.replace(published, entry)
                installed = True
        replace_modules(root, entry / "node_modules")
    action = "installed" if installed else "cached"
    print(f"npm-sync: {action} {root}/node_modules ({key[:12]})", flush=True)
    return True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dir", type=Path, required=True, help="project directory holding package-lock.json")
    parser.add_argument("--node", type=Path, help="Node executable whose directory precedes PATH")
    parser.add_argument("--npm", type=Path, help="npm executable to invoke when syncing")
    parser.add_argument("--ignore-scripts", action="store_true", help="pass --ignore-scripts to npm ci")
    parser.add_argument("--require", action="append", default=[], dest="required",
                        help="project-relative path that must exist for cache reuse")
    args = parser.parse_args()
    sync(args.dir, node=args.node, npm=args.npm, ignore_scripts=args.ignore_scripts, required=args.required)


if __name__ == "__main__":
    main()
