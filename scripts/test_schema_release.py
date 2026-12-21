"""Exercise the release schema gate through its public command."""
import hashlib
import io
import json
import os
import shutil
import sys
import tarfile
from pathlib import Path, PurePosixPath
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


def clean_env(*, strip_git=False, **extra):
    """Build a test subprocess environment without gate deduplication flags."""
    env = {
        key: value for key, value in os.environ.items()
        if key != "BIOMCP_SCHEMAS_MATCHED" and (not strip_git or not key.startswith("GIT_"))
    }
    env.update(extra)
    return env


class SchemaRelease(unittest.TestCase):
    def test_generation_requires_one_named_passing_test(self):
        name = "schemas::checked_in_schemas_match_types"
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "scripts").mkdir()
            shutil.copyfile(ROOT / "scripts/schema_release.py", root / "scripts/schema_release.py")
            cargo = root / "cargo"
            cargo.write_text(
                f"#!{sys.executable}\n"
                "import json, os, pathlib, sys\n"
                "pathlib.Path('invocation.json').write_text(json.dumps({"
                "'args': sys.argv[1:], 'update': os.environ.get('UPDATE_SCHEMAS')}))\n"
                "print(os.environ['TEST_OUTPUT'])\n"
                "sys.exit(int(os.environ.get('TEST_EXIT', '0')))\n"
            )
            cargo.chmod(0o755)
            passed = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out"
            for output, code, succeeds in (
                ("running 0 tests\ntest result: ok. 0 passed; 0 failed;", 0, False),
                (f"test other_test ... ok\n{passed}", 0, False),
                (f"test {name} ... ignored\n{passed}", 0, False),
                (f"test {name} ... ok\n{passed}", 1, False),
                (f"test {name} ... ok\n{passed}", 0, True),
            ):
                with self.subTest(output=output, code=code):
                    result = subprocess.run(
                        [sys.executable, str(root / "scripts/schema_release.py"), "--generate"],
                        cwd=root, capture_output=True, text=True,
                        env=clean_env(PATH=str(root) + os.pathsep + os.environ["PATH"],
                                      TEST_OUTPUT=output, TEST_EXIT=str(code)),
                    )
                    self.assertEqual(result.returncode == 0, succeeds, result.stdout + result.stderr)
                    if not succeeds and code == 0:
                        self.assertIn(f"{name} must run and pass exactly once", result.stderr)
            invocation = json.loads((root / "invocation.json").read_text())
            self.assertEqual(invocation, {
                "args": ["test", "--locked", "-p", "biomcp-types", "--features", "schema",
                         "--test", "types", name, "--", "--exact"],
                "update": "1",
            })

    def test_missing_and_malformed_baselines_fail_closed(self):
        with tempfile.TemporaryDirectory() as folder:
            baseline = Path(folder) / "baseline.json"
            for content in (None, "{", "{}"):
                with self.subTest(content=content):
                    if content is not None:
                        baseline.write_text(content)
                    result = subprocess.run(
                        ["python3", str(ROOT / "scripts/schema_release.py"),
                         "--baseline", str(baseline)],
                        env=clean_env(), capture_output=True, text=True,
                    )
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn("schema release gate:", result.stderr)

    def test_public_gate_accepts_current_schemas_and_rejects_same_major_narrowing(self):
        with tempfile.TemporaryDirectory(prefix="biomcp-schema-proof-") as folder:
            candidate = Path(folder)
            archive = subprocess.check_output(["git", "archive", "--format=tar", "HEAD"], cwd=ROOT)
            with tarfile.open(fileobj=io.BytesIO(archive), mode="r:") as tree:
                members = tree.getmembers()
                for member in members:
                    name = PurePosixPath(member.name)
                    if (name.is_absolute() or ".." in name.parts or "\\" in member.name
                            or not (member.isfile() or member.isdir())):
                        raise ValueError(f"unsafe source archive member: {member.name}")
                tree.extractall(candidate, members=members)
            # Archive timestamps can hide source-copy changes from a shared target.
            for path in (candidate / "crates").rglob("*.rs"):
                path.touch()
            # Keep the job's compiled dependencies when the source copy changes.
            target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
            environment = clean_env(CARGO_TARGET_DIR=str(target))
            schema_test = [
                "cargo", "test", "--locked", "-p", "biomcp-types", "--features", "schema",
                "--test", "types", "schemas::checked_in_schemas_match_types", "--", "--exact",
            ]
            originals = {}
            try:
                command = [sys.executable, str(candidate / "scripts/schema_release.py")]
                subprocess.run(command + ["--generate"], cwd=candidate, env=environment, check=True)
                self.assertFalse((candidate / "target").exists(), "schema proof must reuse the job target")
                # The mechanism test owns its baseline; release qualification owns the release copy.
                schemas = sorted((candidate / "crates/biomcp-types/schemas").glob("*.json"))
                baseline_archive = candidate / "mechanism-baseline.tar.gz"
                with tarfile.open(baseline_archive, "w:gz") as baseline_tree:
                    for schema in schemas:
                        baseline_tree.add(schema, arcname=schema.name)
                baseline = candidate / "mechanism-baseline.json"
                # Another version than the workspace's, so the gate compares for compatibility only.
                baseline.write_text(json.dumps({
                    "version": "0.0.0", "status": "provisional-candidate",
                    "source_commit": subprocess.check_output(
                        ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
                    "archive": baseline_archive.name,
                    "sha256": hashlib.sha256(baseline_archive.read_bytes()).hexdigest(),
                    "schemas": [schema.name for schema in schemas],
                }))
                command += ["--baseline", str(baseline)]
                subprocess.run(command, cwd=candidate, env=environment, check=True)
                # Narrow the compiled consumer pattern and its derived snapshots.
                before = "^chr([1-9]|1[0-9]|2[0-2]|X|Y|M|MT)"
                after = "^chr([1-9]|1[0-9]|2[0-2]|X|Y)"
                source = candidate / "crates/biomcp-types/src/query/variant_input.rs"
                self.assertEqual(source.read_text().count(before), 1)
                self.assertGreater(sum(schema.read_text().count(before) for schema in schemas), 0)
                originals = {path: path.read_bytes() for path in [source, *schemas]}
                source.write_text(source.read_text().replace(before, after))
                for schema in (candidate / "crates/biomcp-types/schemas").glob("*.json"):
                    schema.write_text(schema.read_text().replace(before, after))
                # Consumer generation accepts the jointly changed copies.
                subprocess.run(schema_test, cwd=candidate, env=environment, check=True)
                result = subprocess.run(
                    command, cwd=candidate, env=environment,
                    capture_output=True, text=True,
                )
                self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertIn("incompatible contract", result.stdout + result.stderr)
            finally:
                # Cargo shares local-crate artifacts across these source copies.
                # Newer real-tree sources make Cargo rebuild them, with the real code and
                # source paths, the next time anything needs them, on failure too.
                for path, content in originals.items():
                    path.write_bytes(content)
                for path in (ROOT / "crates").rglob("*.rs"):
                    path.touch()

    def test_landing_gate_compares_only_when_the_branch_changed_its_inputs(self):
        with tempfile.TemporaryDirectory() as folder:
            root, tools = Path(folder) / "repo", Path(folder) / "bin"
            root.mkdir(); tools.mkdir()
            calls = Path(folder) / "calls"
            cargo = tools / "cargo"
            # A passing schema test run; the name is the ninth argument (see the invocation above).
            cargo.write_text("#!/bin/sh\nprintf '%s\\n' \"$9\" >> \"$CARGO_CALLS\"\n"
                             "printf 'test %s ... ok\\ntest result: ok. 1 passed; 0 failed; 0 ignored; "
                             "0 measured; 3 filtered out\\n' \"$9\"\n")
            cargo.chmod(0o755)
            # A baseline of another version than the workspace's, so the comparison is not exact.
            archive = io.BytesIO()
            with tarfile.open(fileobj=archive, mode="w:gz") as tree:
                member = tarfile.TarInfo("a.json"); member.size = 2
                tree.addfile(member, io.BytesIO(b"{}"))
            (Path(folder) / "baseline.tar.gz").write_bytes(archive.getvalue())
            baseline = Path(folder) / "baseline.json"
            baseline.write_text(json.dumps({
                "version": "0.0.0", "status": "released", "source_commit": "0" * 40,
                "archive": "baseline.tar.gz", "sha256": hashlib.sha256(archive.getvalue()).hexdigest(),
                "schemas": ["a.json"]}))
            # The fixture repository must not see the checkout's own Git settings or gate dedup flags.
            env = clean_env(strip_git=True, PATH=str(tools) + os.pathsep + os.environ["PATH"], HOME=folder,
                            GIT_CONFIG_NOSYSTEM="1", CARGO_CALLS=str(calls), SCHEMA_RELEASE_BASE="main")

            def git(*args):
                subprocess.run(["git", "-C", str(root), *args], env=env, check=True, capture_output=True)

            def commit(path):
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text(path)
                git("add", "."); git("commit", "-qm", "Change " + path)

            git("init", "-q", "-b", "main")
            git("config", "user.name", "Fixture"); git("config", "user.email", "fixture@example.invalid")
            commit("README.md")
            compared = ["schemas::generated_schemas_preserve_release_contracts",
                        "schemas::checked_in_schemas_match_types"]
            for number, (path, ran) in enumerate((
                    ("docs/notes.md", []), ("crates/biomcp/src/main.rs", []), ("release/notes.md", []),
                    ("crates/biomcp-types/src/response.rs", compared),
                    ("crates/biomcp-types/schemas/gene-card.json", compared),
                    ("release/schema-reviews.json", compared), ("release/schema-baseline.json", compared),
                    ("scripts/schema_release.py", compared), ("scripts/test_schema_release.py", compared),
                    ("Cargo.lock", compared), ("Makefile", compared))):
                with self.subTest(path=path):
                    git("checkout", "-q", "-b", f"ticket-{number}", "main")
                    commit(path)
                    calls.write_text("")
                    result = subprocess.run([sys.executable, str(ROOT / "scripts/schema_release.py"), "--changed",
                                             "--baseline", str(baseline)],
                                            cwd=root, env=env, capture_output=True, text=True)
                    self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                    self.assertIn("schema-release base=", result.stdout)
                    self.assertEqual(calls.read_text().split(), ran)
            calls.write_text("")
            result = subprocess.run([sys.executable, str(ROOT / "scripts/schema_release.py"), "--changed",
                                     "--baseline", str(baseline)],
                                    cwd=root, env=dict(env, SCHEMA_RELEASE_BASE="missing"),
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("no base from missing", result.stdout)
            self.assertEqual(calls.read_text().split(), compared)
            # Main at release is its own base, so no branch narrows the inputs.
            git("checkout", "-q", "main")
            calls.write_text("")
            result = subprocess.run([sys.executable, str(ROOT / "scripts/schema_release.py"), "--changed",
                                     "--baseline", str(baseline)],
                                    cwd=root, env=env, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("HEAD is main itself", result.stdout)
            self.assertEqual(calls.read_text().split(), compared)
            # When an earlier gate stage already ran biomcp-types schema tests, compare skips the duplicate check.
            calls.write_text("")
            result = subprocess.run([sys.executable, str(ROOT / "scripts/schema_release.py"), "--changed",
                                     "--baseline", str(baseline)],
                                    cwd=root, env=dict(env, BIOMCP_SCHEMAS_MATCHED="1"),
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(calls.read_text().split(), ["schemas::generated_schemas_preserve_release_contracts"])


    def test_cut_writes_the_baseline_that_exact_requires(self):
        with tempfile.TemporaryDirectory() as folder:
            root, tools = Path(folder) / "repo", Path(folder) / "bin"
            (root / "scripts").mkdir(parents=True); tools.mkdir()
            shutil.copyfile(ROOT / "scripts/schema_release.py", root / "scripts/schema_release.py")
            # A schema test run that passes unless CARGO_EXIT says otherwise; the name is the ninth argument.
            (tools / "cargo").write_text("#!/bin/sh\nprintf 'test %s ... ok\\ntest result: ok. 1 passed; "
                                         "0 failed; 0 ignored; 0 measured; 3 filtered out\\n' \"$9\"\n"
                                         "exit \"${CARGO_EXIT:-0}\"\n")
            (tools / "cargo").chmod(0o755)
            env = clean_env(strip_git=True, PATH=str(tools) + os.pathsep + os.environ["PATH"], HOME=folder,
                            GIT_CONFIG_NOSYSTEM="1")
            schemas, release = root / "crates/biomcp-types/schemas", root / "release"
            schemas.mkdir(parents=True); release.mkdir()
            version = lambda number: (root / "Cargo.toml").write_text(f'[workspace.package]\nversion = "{number}"\n')
            version("1.2.3")
            for name in ("b.json", "a.json"):
                (schemas / name).write_text(json.dumps({"$id": name}) + "\n")

            def git(*args):
                return subprocess.run(["git", "-C", str(root), *args], env=env, check=True,
                                      capture_output=True, text=True).stdout.strip()

            def run(*args, **extra):
                return subprocess.run([sys.executable, str(root / "scripts/schema_release.py"), *args],
                                      cwd=root, env=dict(env, **extra), capture_output=True, text=True)

            git("init", "-q", "-b", "main")
            git("config", "user.name", "Fixture"); git("config", "user.email", "fixture@example.invalid")
            git("add", "."); git("commit", "-qm", "Schemas")
            # The previous release's baseline, holding a.json only, with a review.
            previous = io.BytesIO()
            with tarfile.open(fileobj=previous, mode="w:gz") as tree:
                tree.add(schemas / "a.json", arcname="a.json")
            (release / "schema-baseline.tar.gz").write_bytes(previous.getvalue())
            (release / "schema-baseline.json").write_text(json.dumps({
                "version": "1.2.2", "status": "released", "source_commit": git("rev-parse", "HEAD"),
                "archive": "schema-baseline.tar.gz", "schemas": ["a.json"],
                "sha256": hashlib.sha256(previous.getvalue()).hexdigest()}))
            (release / "schema-reviews.json").write_text('{"successors": []}\n')
            git("add", "."); git("commit", "-qm", "Previous baseline")
            source = git("rev-parse", "HEAD")
            # An empty commit, as make passes when SOURCE_COMMIT is unset, refuses instead of comparing.
            result = run("--cut", "")
            self.assertNotEqual(result.returncode, 0, result.stdout)
            self.assertIn("pass SOURCE_COMMIT", result.stderr)
            self.assertEqual(git("status", "--porcelain"), "", "a refused cut writes nothing")
            # The cut refuses when the schemas fail the comparison with the previous baseline.
            result = run("--cut", "main", CARGO_EXIT="1")
            self.assertNotEqual(result.returncode, 0, result.stdout)
            self.assertEqual(git("status", "--porcelain"), "", "a refused cut writes nothing")
            result = run("--cut", "main")
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("comparing with the previous baseline", result.stdout)
            manifest = json.loads((release / "schema-baseline.json").read_text())
            archive = (release / "schema-baseline.tar.gz").read_bytes()
            self.assertEqual(manifest, {
                "version": "1.2.3", "status": "release-candidate", "source_commit": source,
                "archive": "schema-baseline.tar.gz", "sha256": hashlib.sha256(archive).hexdigest(),
                "schemas": ["a.json", "b.json"]})
            self.assertEqual(json.loads((release / "schema-reviews.json").read_text()), {})
            self.assertEqual(run("--cut", "main").returncode, 0)
            self.assertEqual((release / "schema-baseline.tar.gz").read_bytes(), archive, "the cut is deterministic")
            git("add", "."); git("commit", "-qm", "Cut")
            # The default comparison is exact once the baseline names the workspace version.
            for args in (["--exact"], []):
                result = run(*args)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertIn("equals the generated schemas: 2 files", result.stdout)
            git("checkout", "-q", "-b", "elsewhere"); (root / "notes.md").write_text("x\n")
            git("add", "."); git("commit", "-qm", "Elsewhere")
            self.assertEqual(run("--cut", "elsewhere").returncode, 0)
            git("add", "."); git("commit", "-qm", "Cut elsewhere"); git("checkout", "-q", "main")
            both, explicit = (["--exact"], []), (["--exact"],)
            for change, error, modes in (
                    (lambda: git("checkout", "-q", "elsewhere", "--", "release"), "is not an ancestor of HEAD", both),
                    (lambda: (schemas / "c.json").write_text("{}\n"), "1 differ: c.json", both),
                    (lambda: (schemas / "a.json").write_text("{}\n"), "1 differ: a.json", both),
                    (lambda: (release / "schema-reviews.json").write_text('{"successors": []}\n'),
                     "schema-reviews.json must be {}", both),
                    (lambda: version("1.2.4"), "is not the workspace version 1.2.4", explicit)):
                with self.subTest(error=error):
                    change()
                    for args in modes:
                        result = run(*args)
                        self.assertNotEqual(result.returncode, 0, result.stdout)
                        self.assertIn(error, result.stderr)
                    git("checkout", "-q", "HEAD", "--", "."); git("clean", "-qfd", "--", str(schemas))
            # A baseline of an earlier version only needs compatibility.
            version("1.2.4")
            result = run()
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertNotIn("equals the generated schemas", result.stdout)
            (schemas / "a.json").write_text("{}\n")
            result = run("--cut", source)
            self.assertNotEqual(result.returncode, 0, result.stdout)
            self.assertIn(f"not those of {source}; 1 differ: a.json", result.stderr)
    def test_recut_lets_a_schema_change_land_after_the_cut(self):
        """A branch that changes a schema after the cut re-cuts, and its squash passes exact (1511)."""
        with tempfile.TemporaryDirectory() as folder:
            root, tools = Path(folder) / "repo", Path(folder) / "bin"
            (root / "scripts").mkdir(parents=True); tools.mkdir()
            shutil.copyfile(ROOT / "scripts/schema_release.py", root / "scripts/schema_release.py")
            # The comparison passes unless NEEDS_REVIEW is set and the reviews hold none, as a major
            # bump with no review fails; the name is the ninth argument.
            (tools / "cargo").write_text(
                "#!/bin/sh\nif [ -n \"$NEEDS_REVIEW\" ] && "
                "! grep -q successors \"${BIOMCP_SCHEMA_REVIEWS:-/dev/null}\"; "
                "then echo 'incompatible contract: a.json needs a review'; exit 1; fi\n"
                "printf 'test %s ... ok\\ntest result: ok. 1 passed; 0 failed; 0 ignored; "
                "0 measured; 3 filtered out\\n' \"$9\"\n")
            (tools / "cargo").chmod(0o755)
            env = clean_env(strip_git=True, PATH=str(tools) + os.pathsep + os.environ["PATH"], HOME=folder,
                            GIT_CONFIG_NOSYSTEM="1", SCHEMA_RELEASE_BASE="main")
            schemas, release = root / "crates/biomcp-types/schemas", root / "release"
            schemas.mkdir(parents=True); release.mkdir()
            version = lambda number: (root / "Cargo.toml").write_text(f'[workspace.package]\nversion = "{number}"\n')
            version("1.2.3")
            for name in ("a.json", "b.json"):
                (schemas / name).write_text(json.dumps({"$id": name}) + "\n")

            def git(*args):
                return subprocess.run(["git", "-C", str(root), *args], env=env, check=True,
                                      capture_output=True, text=True).stdout.strip()

            def run(*args, **extra):
                return subprocess.run([sys.executable, str(root / "scripts/schema_release.py"), *args],
                                      cwd=root, env=dict(env, **extra), capture_output=True, text=True)

            def refused(error, *args, **extra):
                result = run("--recut", *args, **extra)
                self.assertNotEqual(result.returncode, 0, result.stdout)
                self.assertIn(error, result.stdout + result.stderr)
                self.assertEqual(git("status", "--porcelain"), "", "a refused re-cut writes nothing")

            git("init", "-q", "-b", "main")
            git("config", "user.name", "Fixture"); git("config", "user.email", "fixture@example.invalid")
            git("add", "."); git("commit", "-qm", "Schemas")
            # This version's cut, from a previous release's baseline holding the same schemas.
            previous = io.BytesIO()
            with tarfile.open(fileobj=previous, mode="w:gz") as tree:
                for name in ("a.json", "b.json"):
                    tree.add(schemas / name, arcname=name)
            (release / "schema-baseline.tar.gz").write_bytes(previous.getvalue())
            (release / "schema-baseline.json").write_text(json.dumps({
                "version": "1.2.2", "status": "released", "source_commit": git("rev-parse", "HEAD"),
                "archive": "schema-baseline.tar.gz", "schemas": ["a.json", "b.json"],
                "sha256": hashlib.sha256(previous.getvalue()).hexdigest()}))
            (release / "schema-reviews.json").write_text("{}\n")
            git("add", "."); git("commit", "-qm", "Previous baseline")
            cut_source = git("rev-parse", "HEAD")
            self.assertEqual(run("--cut", "main").returncode, 0)
            git("add", "."); git("commit", "-qm", "Cut")
            # A ticket branch changes a schema in a way that needs a review; main moves on meanwhile.
            base = git("rev-parse", "HEAD")
            git("checkout", "-q", "-b", "ticket")
            (schemas / "a.json").write_text(json.dumps({"$id": "a.json", "type": "string"}) + "\n")
            git("add", "."); git("commit", "-qm", "Change a schema")
            git("checkout", "-q", "main"); (root / "notes.md").write_text("x\n")
            git("add", "."); git("commit", "-qm", "Elsewhere"); git("checkout", "-q", "ticket")
            for args in (["--exact"], []):
                result = run(*args)
                self.assertNotEqual(result.returncode, 0, result.stdout)
                self.assertIn("1 differ: a.json", result.stderr)
            refused("incompatible contract", NEEDS_REVIEW="1")
            (release / "schema-reviews.json").write_text('{"successors": []}\n')
            result = run("--recut", NEEDS_REVIEW="1")
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("comparing with the 1.2.3 baseline and the branch's reviews", result.stdout)
            manifest = json.loads((release / "schema-baseline.json").read_text())
            archive = (release / "schema-baseline.tar.gz").read_bytes()
            self.assertEqual(manifest, {
                "version": "1.2.3", "status": "release-candidate", "source_commit": base,
                "archive": "schema-baseline.tar.gz", "sha256": hashlib.sha256(archive).hexdigest(),
                "schemas": ["a.json", "b.json"], "recut_from": cut_source})
            self.assertEqual(json.loads((release / "schema-reviews.json").read_text()), {})
            git("add", "."); git("commit", "-qm", "Re-cut")
            self.assertEqual(run("--exact").returncode, 0)
            # The landing squashes the branch onto main; the merge base stays an ancestor.
            git("checkout", "-q", "main"); git("merge", "--squash", "ticket"); git("commit", "-qm", "Land ticket")
            for args in (["--exact"], []):
                result = run(*args)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertIn("equals the generated schemas: 2 files", result.stdout)
            # A re-cut follows this version's cut; a baseline of an older version is cut instead.
            version("1.2.4"); git("add", "."); git("commit", "-qm", "Next version")
            refused("is not the workspace version 1.2.4; a re-cut follows this version's cut, so cut instead")

    def test_with_tests_clears_schemas_matched_and_suite_survives_inherited_flag(self):
        """--with-tests strips BIOMCP_SCHEMAS_MATCHED for the child suite, and the suite ignores it if inherited."""
        with tempfile.TemporaryDirectory() as folder:
            root, tools = Path(folder) / "repo", Path(folder) / "bin"
            (root / "scripts").mkdir(parents=True); tools.mkdir()
            shutil.copyfile(ROOT / "scripts/schema_release.py", root / "scripts/schema_release.py")
            marker = Path(folder) / "test-env.json"
            (root / "scripts/test_schema_release.py").write_text(
                "import json, os, pathlib\n"
                f"pathlib.Path({str(marker)!r}).write_text(json.dumps("
                "{'present': 'BIOMCP_SCHEMAS_MATCHED' in os.environ, "
                "'value': os.environ.get('BIOMCP_SCHEMAS_MATCHED')}))\n"
            )
            (root / "Cargo.toml").write_text('[workspace.package]\nversion = "1.2.3"\n')
            calls = Path(folder) / "calls"
            cargo = tools / "cargo"
            cargo.write_text("#!/bin/sh\nprintf '%s\\n' \"$9\" >> \"$CARGO_CALLS\"\n"
                             "printf 'test %s ... ok\\ntest result: ok. 1 passed; 0 failed; 0 ignored; "
                             "0 measured; 3 filtered out\\n' \"$9\"\n")
            cargo.chmod(0o755)
            archive = io.BytesIO()
            with tarfile.open(fileobj=archive, mode="w:gz") as tree:
                member = tarfile.TarInfo("a.json"); member.size = 2
                tree.addfile(member, io.BytesIO(b"{}"))
            (Path(folder) / "baseline.tar.gz").write_bytes(archive.getvalue())
            baseline = Path(folder) / "baseline.json"
            baseline.write_text(json.dumps({
                "version": "0.0.0", "status": "released", "source_commit": "0" * 40,
                "archive": "baseline.tar.gz", "sha256": hashlib.sha256(archive.getvalue()).hexdigest(),
                "schemas": ["a.json"]}))
            env = clean_env(strip_git=True, PATH=str(tools) + os.pathsep + os.environ["PATH"], HOME=folder,
                            GIT_CONFIG_NOSYSTEM="1", CARGO_CALLS=str(calls), SCHEMA_RELEASE_BASE="main",
                            BIOMCP_SCHEMAS_MATCHED="1")

            def git(*args):
                subprocess.run(["git", "-C", str(root), *args], env=env, check=True, capture_output=True)

            def commit(path):
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text(path)
                git("add", "."); git("commit", "-qm", "Change " + path)

            git("init", "-q", "-b", "main")
            git("config", "user.name", "Fixture"); git("config", "user.email", "fixture@example.invalid")
            git("add", "."); git("commit", "-qm", "Base")
            # Unrelated change skips both compare and --with-tests.
            git("checkout", "-q", "-b", "ticket-docs", "main")
            commit("docs/notes.md")
            calls.write_text("")
            result = subprocess.run([sys.executable, str(root / "scripts/schema_release.py"),
                                     "--changed", "--with-tests", "--baseline", str(baseline)],
                                    cwd=root, env=env, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(calls.read_text().split(), [])
            self.assertFalse(marker.exists())
            # Schema input change skips duplicate generation in compare, and clears the flag for test_schema_release.py.
            git("checkout", "-q", "-b", "ticket-schema", "main")
            commit("crates/biomcp-types/src/response.rs")
            calls.write_text("")
            result = subprocess.run([sys.executable, str(root / "scripts/schema_release.py"),
                                     "--changed", "--with-tests", "--baseline", str(baseline)],
                                    cwd=root, env=env, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(calls.read_text().split(), ["schemas::generated_schemas_preserve_release_contracts"])
            self.assertEqual(json.loads(marker.read_text()), {"present": False, "value": None})
        # Running the test suite directly with BIOMCP_SCHEMAS_MATCHED=1 in the parent environment still passes.
        inherited = subprocess.run(
            [sys.executable, "-m", "unittest",
             "scripts.test_schema_release.SchemaRelease.test_landing_gate_compares_only_when_the_branch_changed_its_inputs"],
            cwd=ROOT, env=dict(os.environ, BIOMCP_SCHEMAS_MATCHED="1"),
            capture_output=True, text=True,
        )
        self.assertEqual(inherited.returncode, 0, inherited.stdout + inherited.stderr)


if __name__ == "__main__":
    unittest.main()
