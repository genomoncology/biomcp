"""Test offline Node selection, fail-closed missing Node, and lockfile/platform/Node-keyed npm sync."""

from concurrent.futures import ThreadPoolExecutor
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import mcp_interop  # noqa: E402
import npm_sync  # noqa: E402


def write_stub(path, body):
    path.write_text("#!/bin/sh\n" + body, encoding="utf-8")
    path.chmod(0o755)
    return path


class NpmSyncTests(unittest.TestCase):
    def test_invalidation_on_lockfile_node_version_flags_and_required_file(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            project = root / "site"
            tools = root / "bin"
            cache = root / "npm-cache"
            project.mkdir()
            tools.mkdir()
            calls = root / "npm-calls.log"
            node_ver = root / "node-version.txt"
            node_ver.write_text("v22.23.4\n", encoding="utf-8")
            node = write_stub(tools / "node", f'cat "{node_ver}"\n')
            npm = write_stub(
                tools / "npm",
                f'printf "%s\\n" "$*" >> "{calls}"\n'
                'mkdir -p node_modules/.bin\n'
                'touch node_modules/.bin/astro\n',
            )
            (project / "package.json").write_text('{"name":"site"}\n', encoding="utf-8")
            lockfile = project / "package-lock.json"
            lockfile.write_text('{"lockfileVersion": 3, "v": 1}\n', encoding="utf-8")

            old_cache = os.environ.get("BIOMCP_NPM_CACHE_DIR")
            os.environ["BIOMCP_NPM_CACHE_DIR"] = str(cache)
            try:
                # Cold install runs npm ci once and populates the shared cache.
                self.assertTrue(npm_sync.sync(project, node=node, npm=npm, required=("node_modules/.bin/astro",)))
                self.assertEqual(len(calls.read_text().splitlines()), 1)
                self.assertIn("--prefer-offline", calls.read_text())

                # Repeat in-place skips both cache clone and npm ci.
                self.assertFalse(npm_sync.sync(project, node=node, npm=npm, required=("node_modules/.bin/astro",)))
                self.assertEqual(len(calls.read_text().splitlines()), 1)

                # Removing a required binary forces re-sync (repopulated from host cache without npm ci).
                (project / "node_modules/.bin/astro").unlink()
                self.assertTrue(npm_sync.sync(project, node=node, npm=npm, required=("node_modules/.bin/astro",)))
                self.assertTrue((project / "node_modules/.bin/astro").exists())
                self.assertEqual(len(calls.read_text().splitlines()), 1)

                # Fresh checkout with identical lockfile + Node version hits the host cache with zero npm ci.
                fresh = root / "fresh-site"
                fresh.mkdir()
                (fresh / "package.json").write_text('{"name":"site"}\n', encoding="utf-8")
                (fresh / "package-lock.json").write_text(lockfile.read_text(encoding="utf-8"), encoding="utf-8")
                self.assertTrue(npm_sync.sync(fresh, node=node, npm=npm, required=("node_modules/.bin/astro",)))
                self.assertTrue((fresh / "node_modules/.bin/astro").exists())
                self.assertEqual(len(calls.read_text().splitlines()), 1)

                # Changing Node version invalidates both in-place and shared cache.
                node_ver.write_text("v24.22.3\n", encoding="utf-8")
                self.assertTrue(npm_sync.sync(project, node=node, npm=npm, required=("node_modules/.bin/astro",)))
                self.assertEqual(len(calls.read_text().splitlines()), 2)

                # Changing ignore_scripts invalidates cache.
                self.assertTrue(npm_sync.sync(project, node=node, npm=npm, ignore_scripts=True,
                                              required=("node_modules/.bin/astro",)))
                lines = calls.read_text().splitlines()
                self.assertEqual(len(lines), 3)
                self.assertIn("--ignore-scripts", lines[-1])

                # Changing package-lock.json invalidates cache.
                lockfile.write_text('{"lockfileVersion": 3, "v": 2}\n', encoding="utf-8")
                self.assertTrue(npm_sync.sync(project, node=node, npm=npm, ignore_scripts=True,
                                              required=("node_modules/.bin/astro",)))
                self.assertEqual(len(calls.read_text().splitlines()), 4)
            finally:
                if old_cache is None:
                    os.environ.pop("BIOMCP_NPM_CACHE_DIR", None)
                else:
                    os.environ["BIOMCP_NPM_CACHE_DIR"] = old_cache

    def test_concurrent_cold_sync_runs_npm_ci_once_and_isolates_checkouts(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            tools = root / "bin"
            cache = root / "npm-cache"
            tools.mkdir()
            calls = root / "npm-calls.log"
            node = write_stub(tools / "node", 'printf "v22.23.4\\n"\n')
            npm = write_stub(
                tools / "npm",
                f'printf "install\\n" >> "{calls}"\n'
                'sleep 0.15\n'
                'mkdir -p node_modules/.bin\n'
                'touch node_modules/.bin/astro\n',
            )
            projects = []
            for idx in range(3):
                proj = root / f"checkout-{idx}"
                proj.mkdir()
                (proj / "package.json").write_text('{"name":"site"}\n', encoding="utf-8")
                (proj / "package-lock.json").write_text('{"lockfileVersion": 3, "v": 9}\n', encoding="utf-8")
                projects.append(proj)

            old_cache = os.environ.get("BIOMCP_NPM_CACHE_DIR")
            os.environ["BIOMCP_NPM_CACHE_DIR"] = str(cache)
            try:
                with ThreadPoolExecutor(max_workers=3) as pool:
                    results = list(pool.map(
                        lambda p: npm_sync.sync(p, node=node, npm=npm, required=("node_modules/.bin/astro",)),
                        projects,
                    ))
            finally:
                if old_cache is None:
                    os.environ.pop("BIOMCP_NPM_CACHE_DIR", None)
                else:
                    os.environ["BIOMCP_NPM_CACHE_DIR"] = old_cache

            self.assertEqual(results, [True, True, True])
            self.assertEqual(len(calls.read_text().splitlines()), 1)
            for proj in projects:
                self.assertTrue((proj / "node_modules/.bin/astro").exists())
                self.assertFalse((proj / "node_modules").is_symlink())


class McpInteropNodeTests(unittest.TestCase):
    def test_script_has_zero_live_nodejs_download_logic(self):
        source = (ROOT / "scripts/mcp_interop.py").read_text(encoding="utf-8")
        self.assertNotIn("https://nodejs.org/dist/", source)
        self.assertNotIn('"curl"', source)

    def test_supported_node_version_matches_interop_engine_range(self):
        for version, expected in (
            ("v18.20.4", False),
            ("v20.19.0", False),
            ("v22.23.3", False),
            ("v22.23.4", True),
            ("v22.24.0", True),
            ("v23.5.0", False),
            ("v24.22.0", False),
            ("v24.22.1", True),
            ("v24.22.3", True),
            ("v26.12.0", False),
            ("v26.12.1", True),
        ):
            with self.subTest(version=version):
                self.assertEqual(
                    mcp_interop.supported_node_version(mcp_interop.parse_node_version(version)),
                    expected,
                )

    def test_prefers_compatible_preinstalled_node_with_zero_network_calls(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            tools = root / "bin"
            tools.mkdir()
            write_stub(tools / "node", 'printf "v22.23.4\\n"\n')
            write_stub(tools / "npm", 'exit 0\n')
            write_stub(tools / "curl", 'echo "unexpected network call" >&2; exit 99\n')
            old_path = os.environ.get("PATH", "")
            old_explicit = os.environ.pop("BIOMCP_INTEROP_NODE", None)
            os.environ["PATH"] = str(tools) + os.pathsep + old_path
            try:
                node, npm = mcp_interop.resolve_node()
            finally:
                os.environ["PATH"] = old_path
                if old_explicit is not None:
                    os.environ["BIOMCP_INTEROP_NODE"] = old_explicit
            self.assertEqual(node, tools / "node")
            self.assertEqual(npm, tools / "npm")

    def test_old_system_node_reuses_persistent_cache_without_downloading(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            tools = root / "bin"
            cache = root / "cache"
            tools.mkdir()
            write_stub(tools / "node", 'printf "v18.20.4\\n"\n')
            write_stub(tools / "npm", 'exit 0\n')
            write_stub(tools / "curl", 'echo "unexpected network call" >&2; exit 99\n')

            target = mcp_interop.platform_target()
            cached_bin = cache / f"node-v24.22.3-{target}" / "bin"
            cached_bin.mkdir(parents=True)
            cached_node = write_stub(cached_bin / "node", 'printf "v24.22.3\\n"\n')
            cached_npm = write_stub(cached_bin / "npm", 'exit 0\n')

            old_env = {k: os.environ.get(k) for k in ("PATH", "BIOMCP_NODE_CACHE_DIR", "BIOMCP_INTEROP_NODE")}
            os.environ["PATH"] = str(tools) + os.pathsep + os.defpath
            os.environ["BIOMCP_NODE_CACHE_DIR"] = str(cache)
            os.environ.pop("BIOMCP_INTEROP_NODE", None)
            try:
                node, npm = mcp_interop.resolve_node()
            finally:
                for key, value in old_env.items():
                    if value is None:
                        os.environ.pop(key, None)
                    else:
                        os.environ[key] = value
            self.assertEqual(node, cached_node)
            self.assertEqual(npm, cached_npm)

    def test_missing_or_old_node_without_cache_fails_closed_with_zero_downloads(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            tools = root / "bin"
            cache = root / "empty-cache"
            tools.mkdir()
            cache.mkdir()
            write_stub(tools / "curl", 'echo "unexpected network call" >&2; exit 99\n')

            for case, stub_version in (("missing", None), ("too-old", "v20.19.0")):
                with self.subTest(case=case):
                    node_stub = tools / "node"
                    if stub_version is None:
                        node_stub.unlink(missing_ok=True)
                    else:
                        write_stub(node_stub, f'printf "{stub_version}\\n"\n')
                    env = {
                        **os.environ,
                        "PATH": str(tools),
                        "BIOMCP_NODE_CACHE_DIR": str(cache),
                    }
                    env.pop("BIOMCP_INTEROP_NODE", None)
                    result = subprocess.run(
                        [sys.executable, str(ROOT / "scripts/mcp_interop.py"), "/nonexistent/biomcp"],
                        cwd=root, env=env, capture_output=True, text=True,
                    )
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn("Live downloads from nodejs.org are disabled", result.stderr)
                    self.assertNotIn("unexpected network call", result.stderr)

    def test_sync_uv_reuses_stamped_venv_and_tries_offline_first(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            project = root / "interop"
            tools = root / "bin"
            project.mkdir()
            tools.mkdir()
            (project / "uv.lock").write_text("version = 1\n", encoding="utf-8")
            calls = root / "uv-calls.log"
            write_stub(
                tools / "uv",
                f'printf "%s\\n" "$*" >> "{calls}"\n'
                f'mkdir -p "{project / ".venv"}"\n',
            )
            old_path = os.environ.get("PATH", "")
            os.environ["PATH"] = str(tools) + os.pathsep + old_path
            try:
                self.assertTrue(mcp_interop.sync_uv(project))
                lines = calls.read_text().splitlines()
                self.assertEqual(len(lines), 1)
                self.assertIn("--offline", lines[0])

                # Second call reuses the stamped .venv without running uv at all.
                self.assertFalse(mcp_interop.sync_uv(project))
                self.assertEqual(len(calls.read_text().splitlines()), 1)
            finally:
                os.environ["PATH"] = old_path

    def test_cli_entry_uses_preinstalled_node_and_reuses_deps(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            project = root / "tests" / "interop"
            tools = root / "bin"
            project.mkdir(parents=True)
            tools.mkdir()
            binary = write_stub(root / "biomcp", 'exit 0\n')
            (project / "package.json").write_text('{"name":"interop"}\n', encoding="utf-8")
            (project / "package-lock.json").write_text('{"lockfileVersion": 3}\n', encoding="utf-8")
            (project / "uv.lock").write_text("version = 1\n", encoding="utf-8")
            (project / "check.py").write_text("print('ok')\n", encoding="utf-8")
            # Pre-populate both caches with matching stamps.
            lock_sha = hashlib.sha256((project / "package-lock.json").read_bytes()).hexdigest()
            stamp = npm_sync.make_stamp(lock_sha, "v22.23.4", ignore_scripts=True)
            (project / "node_modules" / ".bin").mkdir(parents=True)
            (project / "node_modules" / ".bin" / "mcp-inspector").write_text("", encoding="utf-8")
            (project / "node_modules" / npm_sync.STAMP_NAME).write_text(stamp, encoding="utf-8")
            uv_sha = hashlib.sha256((project / "uv.lock").read_bytes()).hexdigest()
            (project / ".venv").mkdir()
            (project / ".venv" / mcp_interop.UV_STAMP).write_text(f"{uv_sha}\n{sys.executable}\n", encoding="utf-8")

            write_stub(tools / "node", 'printf "v22.23.4\\n"\n')
            write_stub(tools / "npm", 'echo "unexpected npm ci" >&2; exit 97\n')
            write_stub(tools / "curl", 'echo "unexpected curl" >&2; exit 98\n')
            write_stub(tools / "uv", 'if [ "$1" = sync ]; then echo "unexpected uv sync" >&2; exit 96; fi\nexit 0\n')
            env = {**os.environ, "PATH": str(tools) + os.pathsep + os.defpath}
            env.pop("BIOMCP_INTEROP_NODE", None)
            result = subprocess.run(
                [sys.executable, str(ROOT / "scripts/mcp_interop.py"), str(binary)],
                cwd=root, env=env, capture_output=True, text=True,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("using pre-installed Node v22.23.4", result.stdout)
            self.assertIn("npm-sync: reusing", result.stdout)
            self.assertIn("reusing tests/interop/.venv", result.stdout)


if __name__ == "__main__":
    unittest.main()
