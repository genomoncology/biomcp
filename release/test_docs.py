"""Public package descriptions and staged release notes preserve migration guidance."""
from email.parser import Parser
from importlib.util import find_spec
from pathlib import Path
import json
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch
from urllib.parse import unquote, urlsplit
import zipfile

from release.artifacts import python_wheel, wheel
from release.test_licenses import write_payloads
from release.workflow import release_notes


class PublicDocs(unittest.TestCase):
    def assert_release_links(self, markdown, version):
        root = Path(__file__).resolve().parents[1]
        links = re.findall(r"\]\(([^)\s]+)\)", markdown)
        repo = "https://github.com/genomoncology/biomcp/"
        tagged = re.compile(rf"(blob|tree)/v{re.escape(version)}/(.+)")
        found = []
        for link in links:
            self.assertTrue(urlsplit(link).scheme, f"Unresolved relative link: {link}")
            if not link.startswith(repo):
                continue
            target = urlsplit(link)
            match = tagged.fullmatch(target.path.removeprefix("/genomoncology/biomcp/"))
            self.assertIsNotNone(match, f"Link does not point to the release tag: {link}")
            kind, path = match.groups()
            path = unquote(path).rstrip("/")
            # The tag has yet to be published. The candidate commit supplies its tree.
            result = subprocess.run(["git", "cat-file", "-t", f"HEAD:{path}"], cwd=root,
                                    capture_output=True, text=True, check=False)
            self.assertEqual(result.stdout.strip(), kind, f"Missing release target: {link}")
            if target.fragment and kind == "blob":
                headings = re.findall(r"^#+ (.+)$", (root / path).read_text(), re.MULTILINE)
                anchors = {re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-") for h in headings}
                self.assertIn(unquote(target.fragment), anchors, f"Missing release anchor: {link}")
            found.append(path)
        self.assertIn("docs/upgrade.md", found)

    def test_both_pypi_pages_lead_with_installation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with zipfile.ZipFile(self.cli_wheel(root)) as archive:
                metadata = Parser().parsestr(archive.read('biomcp_cli-1.0.0.dist-info/METADATA').decode())
            self.assertEqual(metadata['Description-Content-Type'], 'text/markdown')
            self.assertIn('# BioMCP\n', metadata.get_payload())
            self.assertNotIn('](docs/', metadata.get_payload())
            self.assertNotIn('](sdlc/', metadata.get_payload())
            cli = metadata.get_payload()
            self.assertIn('pip install biomcp-cli', cli)
            self.assertNotIn('## Develop', cli)
            with zipfile.ZipFile(python_wheel(root, '1.0.0')) as archive:
                page = Parser().parsestr(archive.read('biomcp_python-1.0.0.dist-info/METADATA').decode()).get_payload()
            self.assertLess(page.index('pip install --upgrade biomcp-python'), page.index('biomcp-python==0.7.3'))
            self.assertLess(page.index('biomcp-python==0.7.3'), page.index('biomcp run'))
            self.assertIn('no longer gets updates', page)
            self.assertIn('/blob/v1.0.0/docs/upgrade.md', page)
            for text in (cli, page):
                self.assertTrue(all(link.startswith('https://') for link in re.findall(r'\]\(([^)]+)\)', text)))

    def cli_wheel(self, root):
        write_payloads(root)
        binary = root / 'biomcp'
        binary.write_bytes(b'candidate')
        return wheel(root, binary, {'version': '1.0.0', 'platform': 'linux_x86_64',
                                    'distribution': 'biomcp-cli'})

    def test_cli_wheel_describes_biomcp_and_hides_the_registry_line(self):
        with tempfile.TemporaryDirectory() as directory:
            with zipfile.ZipFile(self.cli_wheel(Path(directory))) as archive:
                metadata = Parser().parsestr(archive.read('biomcp_cli-1.0.0.dist-info/METADATA').decode())
        with self.subTest('summary'):
            self.assertEqual(metadata.get_all('Summary'), [
                'Biomedical MCP server and command line tool: PubMed, ClinicalTrials.gov, ClinVar, openFDA and more'])
        with self.subTest('keywords'):
            self.assertEqual(metadata.get_all('Keywords'), [
                'mcp,biomedical,bioinformatics,pubmed,clinical-trials,clinvar,openfda,genomics,ai-agents'])
        with self.subTest('categories'):
            self.assertEqual(metadata.get_all('Classifier'), [
                'Development Status :: 5 - Production/Stable',
                'Environment :: Console',
                'Intended Audience :: Science/Research',
                'License :: OSI Approved :: MIT License',
                'Programming Language :: Rust',
                'Topic :: Scientific/Engineering :: Bio-Informatics'])
        with self.subTest('registry line'):
            self.assertEqual(metadata.get_payload().splitlines()[-2:],
                             ['', '<!-- mcp-name: io.github.genomoncology/biomcp -->'])
            self.assertEqual(metadata.get_payload().count('mcp-name'), 1)

    @unittest.skipUnless(find_spec('readme_renderer') and find_spec('twine'),
                         'requires the readme-renderer[md] and twine pinned in release/toolchain.json')
    def test_pypi_accepts_the_wheel_and_shows_no_registry_line(self):
        from release.check_pypi import rendered
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            artifact = self.cli_wheel(root)
            result = subprocess.run([sys.executable, '-m', 'twine', 'check', '--strict', str(artifact)],
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            version, markdown, html = rendered(root, 'biomcp-cli')
            self.assertEqual(version, '1.0.0')
            self.assertIn('mcp-name: io.github.genomoncology/biomcp -->', markdown)
            self.assertIn('BioMCP documentation', html)
            self.assertNotIn('mcp-name', html)
            with patch('release.artifacts.MARKER', 'mcp-name: io.github.genomoncology/biomcp'):
                self.cli_wheel(root)
            with self.assertRaisesRegex(ValueError, 'shows the registry line'):
                rendered(root, 'biomcp-cli')

    def test_staged_notes_include_migration_and_candidate_schema_ids(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source_root = Path(__file__).resolve().parents[1]
            source = root / 'source'
            schemas = source / 'crates/biomcp-types/schemas'
            shutil.copytree(source_root / 'crates/biomcp-types/schemas', schemas)
            (source / 'release').mkdir()
            for name in ('schema-baseline.tar.gz', 'migration-schema-baseline.tar.gz'):
                shutil.copyfile(source_root / 'release' / name, source / 'release' / name)
            with patch('release.notes.ROOT', source):
                release_notes(root, '1.0.0', 'a' * 40)
                before_refresh = (root / 'RELEASE-NOTES.md').read_text()
                with tarfile.open(source / 'release/schema-baseline.tar.gz', 'w:gz') as archive:
                    for schema in sorted(schemas.glob('*.json')):
                        archive.add(schema, arcname=schema.name)
                release_notes(root, '1.0.0', 'a' * 40)
            notes = (root / 'RELEASE-NOTES.md').read_text()
            self.assertEqual(notes, before_refresh)
            for name in ('adverse-event-faers-card', 'adverse-event-maude-card',
                         'adverse-event-drugs', 'adverse-event-reactions',
                         'adverse-event-devices', 'adverse-event-narrative',
                         'adverse-event-identifiers'):
                current_id = json.loads((schemas / (name + '.json')).read_text())['$id']
                self.assertIn(' | `' + current_id + '` |', notes)
            self.assert_release_links(notes, '1.0.0')
            self.assertNotIn('FHIR', notes)  # Not promised for any version (Ian, 2026-12-20).
            self.assertIn('## Changed schema identities', notes)
            self.assertIn('biomcp.adverse-event-faers-card/', notes)
            self.assertIn('gh attestation verify ARTIFACT', notes)
