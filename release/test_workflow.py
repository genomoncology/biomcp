"""Release staging contracts exercised through the operator command."""
from contextlib import redirect_stderr
import hashlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest
import zipfile

from release.artifacts import python_wheel
from release.test_licenses import archive as write_archive, payloads, wheel_fixture, write_payloads


EXPANDED = "---\nname: biomcp\n---\n\nGenerated command map\n\nBioMCP guide\n"


class Staging(unittest.TestCase):
    def test_tag_requires_one_release_date_in_changelog_and_citation(self):
        from release.workflow import release_date
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            citation = "cff-version: 1.2.0\nversion: 1.0.0\n"
            for changelog, cited, accepted in [
                ("# Changelog\n\n## 1.0.0 (2026-12-15)\n", "date-released: '2026-12-15'\n", True),
                ("# Changelog\n\n## 1.0.0\n", "date-released: '2026-12-15'\n", False),
                ("# Changelog\n\n## 1.0.0 (2026-12-15)\n", "", False),
                ("# Changelog\n\n## 1.0.0 (2026-12-15)\n", "date-released: '2026-12-16'\n", False),
                ("# Changelog\n\n## 0.9.3 (2026-12-15)\n", "date-released: '2026-12-15'\n", False),
            ]:
                with self.subTest(changelog=changelog, cited=cited):
                    (root / "CHANGELOG.md").write_text(changelog)
                    (root / "CITATION.cff").write_text(citation + cited)
                    if accepted:
                        self.assertEqual(release_date(root, "1.0.0"), "2026-12-15")
                    else:
                        with self.assertRaisesRegex(ValueError, "date-released"):
                            release_date(root, "1.0.0")

    def test_workflow_attests_all_subjects_before_candidate_upload(self):
        workflow = Path(".github/workflows/release.yml").read_text()
        stage = workflow.split("\n  stage:\n", 1)[1].split("\n  staged-homebrew:\n", 1)[0]
        self.assertIn("subject-checksums: ${{ runner.temp }}/subjects.sha256", stage)
        self.assertIn("create-storage-record: false", stage)
        self.assertIn("push-to-registry: false", stage)
        attest = re.search(r"      - name: Attest every staged artifact\n(.*?)(?=      - )", stage, re.S)
        self.assertIsNotNone(attest)
        self.assertRegex(attest[1], r"uses: actions/attest@[0-9a-f]{40}")
        self.assertIn("if: github.event_name != 'workflow_dispatch' || inputs.rehearsal != true || github.event.repository.private != true", attest[1])
        self.assertNotIn('continue-on-error', attest[1])
        checksum = re.search(r"      - name: Retain every staged artifact checksum\n(.*?)(?=      - )", stage, re.S)
        self.assertIsNotNone(checksum)
        self.assertIn('name: release-subject-checksums', checksum[1])
        self.assertIn('path: ${{ runner.temp }}/subjects.sha256', checksum[1])
        self.assertIn('if-no-files-found: error', checksum[1])
        self.assertNotIn('if:', checksum[1])
        self.assertIn("SIGNED: ${{ steps.provenance.outcome == 'success' }}", stage)
        self.assertIn('Unsigned private rehearsal:', stage)
        self.assertLess(stage.index("release/secrets.py artifacts"), attest.start())
        self.assertLess(attest.end(), stage.index("name: release-candidate"))
        # Artifact signing remains isolated from channel publication credentials.
        self.assertIn('      id-token: write', stage)
        self.assertIn('      attestations: write', stage)
        self.assertNotIn('      packages: write', stage)
        self.assertNotIn('      contents: write', stage)

    def test_tag_builds_skip_cache_restore(self):
        workflow = Path('.github/workflows/release.yml').read_text()
        caches = re.findall(r'      - uses: actions/cache@[^\n]+\n(.*?)(?=      - |\Z)', workflow, re.S)
        self.assertTrue(caches)
        for cache in caches:
            self.assertIn("        if: github.ref_type != 'tag'\n", cache)

    def test_platform_matrix_assigns_full_and_os_smoke_scopes(self):
        from release.workflow import PLATFORMS
        scopes = {(row["os"], row["platform"]): row["installed_scope"] for row in PLATFORMS}
        self.assertEqual(scopes, {
            ("ubuntu-24.04", "manylinux_2_28_x86_64"): "full",
            ("ubuntu-24.04-arm", "manylinux_2_28_aarch64"): "full",
            ("macos-15", "macosx_11_0_arm64"): "full",
            ("macos-15-intel", "macosx_11_0_x86_64"): "os-smoke",
            ("windows-2022", "win_amd64"): "os-smoke",
        })

    def prepare(self, root):
        artifacts = root / "artifacts"
        platforms = ["manylinux_2_28_x86_64", "manylinux_2_28_aarch64",
                     "macosx_11_0_x86_64", "macosx_11_0_arm64", "win_amd64"]
        archives = ["linux-x86_64.tar.gz", "linux-arm64.tar.gz",
                    "darwin-x86_64.tar.gz", "darwin-arm64.tar.gz", "windows-x86_64.zip"]
        for platform, archive in zip(platforms, archives):
            directory = artifacts / platform
            directory.mkdir(parents=True)
            _, record = wheel_fixture(directory, platform)
            python_wheel(directory / "python", record["version"])
            write_payloads(directory)
            (directory / "release.json").write_text(json.dumps(record))
            (directory / "SKILL.md").write_text(EXPANDED)
            name = "biomcp-" + archive
            write_archive(directory / name, {"biomcp": platform.encode(), **payloads()})
            digest = hashlib.sha256((directory / name).read_bytes()).hexdigest()
            (directory / (name + ".sha256")).write_text(digest + "  " + name + "\n")
            write_archive(directory / ("biomcp-" + platform + ".mcpb"), payloads())
            registry = {"name": "io.github.genomoncology/biomcp", "version": "1.0.0"}
            (directory / "server.json").write_text(json.dumps(registry))
            if platform.startswith("manylinux"):
                arch = "amd64" if platform.endswith("x86_64") else "arm64"
                layer = directory / "layer.tar"
                write_archive(layer, {"usr/share/doc/biomcp/" + name: value for name, value in payloads().items()})
                write_archive(directory / ("biomcp-container-" + arch + ".tar"), {
                    "manifest.json": b'[ {"Layers": ["layer.tar"]} ]', "layer.tar": layer.read_bytes()})
                layer.unlink()
        plugin = root / "plugin"
        (plugin / ".claude-plugin").mkdir(parents=True)
        (plugin / ".claude-plugin/plugin.json").write_text('{"name":"biomcp","version":"1.0.0","skills":["./skills/"]}')
        (plugin / ".claude-plugin/marketplace.json").write_text('{"name":"biomcp","plugins":[{"name":"biomcp","source":"./","version":"1.0.0","mcpServers":{"biomcp":{"command":"biomcp","args":["serve"]}}}]}')
        (plugin / "skills").mkdir()
        (plugin / "skills/SKILL.md").write_text("---\nname: biomcp\n---\n\n<!-- {{front-map}} -->\n\nBioMCP guide\n")
        (plugin / "skills/use-cases").mkdir()
        (plugin / "skills/use-cases/01-example.md").write_text("# Example\n")
        return artifacts, plugin

    def stage(self, root, artifacts, plugin):
        return subprocess.run([sys.executable, "release/workflow.py", "stage",
                               "--artifacts", str(artifacts), "--plugin", str(plugin),
                               "--version", "1.0.0", "--revision", "a" * 40,
                               "--output", str(root / "staged")], capture_output=True, text=True)

    def test_stage_preserves_public_channels_and_native_payloads(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            artifacts, plugin = self.prepare(root)
            result = self.stage(root, artifacts, plugin)
            self.assertEqual(result.returncode, 0, result.stderr)
            staged = root / "staged"
            formula = (staged / "biomcp.rb").read_text()
            for arch in ["arm64", "x86_64"]:
                self.assertIn("https://github.com/genomoncology/biomcp/releases/download/v1.0.0/biomcp-darwin-" + arch + ".tar.gz", formula)
                digest = hashlib.sha256((artifacts / ("macosx_11_0_" + arch) / ("biomcp-darwin-" + arch + ".tar.gz")).read_bytes()).hexdigest()
                self.assertIn(digest, formula)
            self.assertNotIn("file:", formula)
            self.assertEqual(len(list(staged.glob("biomcp_cli-*.whl"))), 5)
            self.assertTrue((staged / "biomcp_python-1.0.0-py3-none-any.whl").is_file())
            self.assertEqual(len(list(staged.glob("*.mcpb"))), 3)
            self.assertEqual(len(list(staged.glob("biomcp-container-*.tar"))), 2)
            self.assertEqual((staged / "install.sh").read_bytes(), Path("release/install.sh").read_bytes())
            notes = (staged / "RELEASE-NOTES.md").read_text()
            self.assertIn("gh attestation verify", notes)
            self.assertIn("--source-ref refs/tags/v1.0.0", notes)
            self.assertIn("macOS 11.0 or later", notes)
            candidate = (staged / "candidate.json").read_text()
            self.assertEqual(json.loads(candidate)["macos_floor"], "11.0")
            for text in (notes, candidate):
                self.assertIsNone(re.search(r"\bIan\b|rehears|no-op|\bprivate\b|\bcandidate\b", text, re.I))
            self.assertIn("--repo genomoncology/biomcp", notes)
            self.assertIn("a" * 40, notes)
            checksums = root / "subjects.sha256"
            subjects = subprocess.run([sys.executable, "release/workflow.py", "subjects",
                                       "--artifacts", str(staged), "--output", str(checksums)],
                                      capture_output=True, text=True)
            self.assertEqual(subjects.returncode, 0, subjects.stderr)
            actual = {name: digest for digest, name in
                      (line.split("  ", 1) for line in checksums.read_text().splitlines())}
            expected = {path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                        for path in staged.iterdir()}
            self.assertEqual(actual, expected)
            with zipfile.ZipFile(staged / "biomcp-plugin.zip") as archive:
                self.assertIn(".claude-plugin/marketplace.json", archive.namelist())
                for name, data in payloads().items():
                    self.assertEqual(archive.read(name), data)
                self.assertEqual(archive.read("skills/SKILL.md").decode(), EXPANDED)
                self.assertNotIn("skills/use-cases/01-example.md", archive.namelist())
                self.assertEqual(json.loads(archive.read(".claude-plugin/plugin.json"))["skills"], ["./skills/"])

    def test_stage_refuses_incomplete_or_mixed_candidates(self):
        for defect in ["missing-platform", "revision", "checksum", "registry", "plugin", "skills", "plugin-version",
                       "raw-guide", "mixed-guide", "python"]:
            with self.subTest(defect=defect), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                artifacts, plugin = self.prepare(root)
                linux = artifacts / "manylinux_2_28_x86_64"
                if defect == "missing-platform":
                    (linux / "release.json").unlink()
                elif defect == "python":
                    next((linux / "python").glob("*.whl")).write_bytes(b"corrupt")
                elif defect == "revision":
                    path = linux / "release.json"
                    path.write_text(path.read_text().replace("a" * 40, "b" * 40))
                elif defect == "checksum":
                    (linux / "biomcp-linux-x86_64.tar.gz").write_bytes(b"corrupt")
                elif defect == "registry":
                    (linux / "server.json").write_text('{"version":"0.9.3"}')
                elif defect == "plugin":
                    (plugin / ".claude-plugin/plugin.json").write_text('{"name":"other"}')
                elif defect == "raw-guide":
                    for path in artifacts.glob("*/SKILL.md"):
                        path.write_text((plugin / "skills/SKILL.md").read_text())
                elif defect == "mixed-guide":
                    (linux / "SKILL.md").write_text("Older guide\n")
                elif defect == "skills":
                    (plugin / ".claude-plugin/plugin.json").write_text('{"name":"biomcp"}')
                else:
                    path = plugin / ".claude-plugin/plugin.json"
                    metadata = json.loads(path.read_text())
                    del metadata['version']
                    path.write_text(json.dumps(metadata))
                self.assertNotEqual(self.stage(root, artifacts, plugin).returncode, 0)

    def test_subjects_refuse_missing_empty_or_unsafe_staging(self):
        for defect in ["missing", "empty", "symlink", "newline", "output-inside"]:
            with self.subTest(defect=defect), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                staged = root / "staged"
                if defect != "missing":
                    staged.mkdir()
                if defect == "symlink":
                    (root / "outside").write_bytes(b"outside")
                    (staged / "link").symlink_to(root / "outside")
                elif defect == "newline":
                    (staged / "bad\nname").touch()
                output = root / "subjects.sha256"
                if defect == "output-inside":
                    (staged / "artifact").write_bytes(b"candidate")
                    output = staged / "subjects.sha256"
                result = subprocess.run([sys.executable, "release/workflow.py", "subjects",
                                         "--artifacts", str(staged), "--output", str(output)],
                                        capture_output=True, text=True)
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(output.exists())


ROOT = Path(__file__).resolve().parents[1]


def append_merge(root, merged_files):
    """A scratch repository whose HEAD merges an unrelated public main with a candidate.

    Returns the candidate commit. merged_files is the merge's tree: the candidate's alone, or with
    public main's old path kept, as a plain unrelated-histories merge would keep it; "single" makes
    HEAD an ordinary commit on the candidate instead of a merge."""
    env = {"PATH": os.environ["PATH"], "HOME": str(root), "GIT_CONFIG_NOSYSTEM": "1",
           "GIT_AUTHOR_NAME": "Release", "GIT_AUTHOR_EMAIL": "release@example.org",
           "GIT_COMMITTER_NAME": "Release", "GIT_COMMITTER_EMAIL": "release@example.org"}

    def git(*args, stdin=None):
        return subprocess.run(["git", "-C", str(root), *args], env=env, input=stdin, check=True,
                              capture_output=True, text=True).stdout.strip()

    def commit(files, *parents):
        for name in git("ls-files").splitlines():
            (root / name).unlink()
        for name, text in files.items():
            (root / name).write_text(text)
        git("add", "--all")
        tree = git("write-tree")
        return git("commit-tree", tree, *[flag for parent in parents for flag in ("-p", parent)], stdin="commit\n")

    git("init", "--quiet")
    public = commit({"pyproject.toml": "old\n"})
    candidate = commit({"Cargo.toml": "new\n"})
    files = {"Cargo.toml": "new\n", **({"pyproject.toml": "old\n"} if merged_files == "both" else {})}
    parents = (candidate,) if merged_files == "single" else (public, candidate)
    git("update-ref", "HEAD", commit(files, *parents))
    return candidate


class TaggedMerge(unittest.TestCase):
    def tagged_merge(self, root, *args):
        return subprocess.run([sys.executable, str(ROOT / "release/workflow.py"), "tagged-merge", *args],
                              cwd=root, capture_output=True, text=True)

    def test_tag_refuses_a_merge_whose_files_differ_from_the_qualified_candidate(self):
        for merged, accepted, reason in [("candidate", True, ""),
                                         ("both", False, "files differ from its second parent"),
                                         ("single", False, "HEAD has 1 parents, not 2")]:
            with self.subTest(merged=merged), tempfile.TemporaryDirectory() as temporary:
                candidate = append_merge(Path(temporary), merged)
                result = self.tagged_merge(temporary)
                if accepted:
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertIn(candidate, result.stderr)
                    self.assertEqual(self.tagged_merge(temporary, "--qualified", candidate).returncode, 0)
                    wrong = self.tagged_merge(temporary, "--qualified", "f" * 40)
                    self.assertNotEqual(wrong.returncode, 0)
                    self.assertIn("is not the qualified commit " + "f" * 40, wrong.stderr)
                else:
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn(reason, result.stderr)

    def test_candidate_job_checks_the_tagged_merge_before_scanning_or_building(self):
        workflow = Path(".github/workflows/release.yml").read_text()
        candidate = workflow.split("\n  candidate:\n", 1)[1].split("\n  qualify:\n", 1)[0]
        step = re.search(r"      - name: Check the tagged merge's files equal its qualified second parent\n(.*?)(?=      - )",
                         candidate, re.S)
        self.assertIsNotNone(step)
        self.assertIn("        if: github.event_name == 'push'\n", step[1])
        self.assertIn("run: python3 release/workflow.py tagged-merge\n", step[1])
        self.assertNotIn("continue-on-error", step[1])
        self.assertLess(step.start(), candidate.index("make audit"))
        self.assertLess(step.start(), candidate.index("make secrets-full"))


class AppendCheck(unittest.TestCase):
    def test_release_session_check_refuses_any_skipped_ledger_test(self):
        from release.append_check import LEDGER_TESTS, ledger

        class Ledger(unittest.TestCase):
            def test_runs(self):
                self.assertTrue(os.environ["BIOMCP_APPEND_HISTORY"])

            def test_skips(self):
                self.skipTest("requires the complete public append ancestry")

        before = os.environ.get("BIOMCP_APPEND_HISTORY")
        self.assertEqual(LEDGER_TESTS, ("release.test_append_history.ReviewedPublicHistory",
                                        "release.test_append_history.ReviewedSiblingHistory"))
        makefile = (ROOT / "Makefile").read_text()
        self.assertNotIn("ReviewedPublicHistory", makefile)
        self.assertNotIn("ReviewedSiblingHistory", makefile)
        with redirect_stderr(io.StringIO()):
            self.assertEqual(ledger(ROOT, ROOT / "findings.json", unittest.TestSuite([Ledger("test_runs")])), 1)
            # unittest counts a skipped test as run.
            with self.assertRaisesRegex(ValueError, "2 ran, 0 failed, 1 skipped"):
                ledger(ROOT, ROOT / "findings.json", unittest.TestSuite([Ledger("test_runs"), Ledger("test_skips")]))
            with self.assertRaisesRegex(ValueError, "0 ran"):
                ledger(ROOT, ROOT / "findings.json", unittest.TestSuite())
            # The real ledger tests cannot pass on a history that is not there.
            with self.assertRaisesRegex(ValueError, "must run and pass"):
                ledger(ROOT / "absent-history", ROOT / "absent-findings.json")
            # Running the append-history suite without BIOMCP_APPEND_HISTORY fails closed instead of skipping.
            bare = unittest.defaultTestLoader.loadTestsFromNames(LEDGER_TESTS)
            self.assertEqual(bare.countTestCases(), 4)
            bare_result = unittest.TextTestRunner(stream=io.StringIO()).run(bare)
            self.assertEqual(bare_result.skipped, [])
            self.assertFalse(bare_result.wasSuccessful())
        self.assertEqual(os.environ.get("BIOMCP_APPEND_HISTORY"), before)

    def test_release_session_check_refuses_a_merge_of_another_candidate_before_scanning(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            candidate = append_merge(root, "candidate")
            (root / "findings.json").write_text("[]")
            env = {**os.environ, "PYTHONPATH": str(ROOT)}
            command = [sys.executable, "-m", "release.append_check", "--findings", "findings.json", "--qualified"]
            result = subprocess.run([*command, "f" * 40], cwd=root, env=env, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("is not the qualified commit", result.stderr)
            self.assertNotIn("secrets", result.stdout + result.stderr)
            # With the right commit it goes on to the scan, which this scratch checkout cannot run.
            result = subprocess.run([*command, candidate], cwd=root, env=env, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("secrets-full", result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
