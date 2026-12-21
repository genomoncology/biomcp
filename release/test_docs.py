"""Public package descriptions and staged release notes preserve migration guidance."""
from email.parser import Parser
from pathlib import Path
import json
import re
import shutil
import subprocess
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
            write_payloads(root)
            binary = root / 'biomcp'
            binary.write_bytes(b'candidate')
            artifact = wheel(root, binary, {'version': '1.0.0', 'platform': 'linux_x86_64',
                                            'distribution': 'biomcp-cli'})
            with zipfile.ZipFile(artifact) as archive:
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
