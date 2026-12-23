"""Exercise documentation contracts in-process against minimal fixtures."""

import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
if str(ROOT / "scripts") not in sys.path:
    sys.path.insert(0, str(ROOT / "scripts"))

import check_docs  # noqa: E402
from check_docs import ENTITY_TOOLS, RETIRED_TOOLS, SHARED_TOOLS  # noqa: E402
from check_front_map import catalog_ceiling, check_configuration_catalog, compact_bytes  # noqa: E402
from configuration_examples import DOCUMENT as MCP_REFERENCE  # noqa: E402
from parity import (  # noqa: E402
    END as PARITY_END,
    HEADER as PARITY_HEADER,
    LEDGER_END,
    LEDGER_START,
    START as PARITY_START,
    UPGRADE_END,
    UPGRADE_START,
    table,
    upgrade,
)

FAKE_SERVER = """#!/usr/bin/env python3
import json, sys
ACTIONS = %s
if sys.argv[1] == "sync":
    print(json.dumps({"status": "complete", "result": {"rows": 1}}))
    sys.exit(0)
tools = []
full = "--catalog" in sys.argv and sys.argv[sys.argv.index("--catalog") + 1] == "full"
for name in (%s if full else ["search_tools", "call_tool"]):
    schema = {"type": "object", "required": ["action"], "additionalProperties": False,
              "properties": {"action": {"enum": ACTIONS},
                             "get": {"type": "object", "properties": {"id": {"type": ["array", "string"]}}},
                             "search": {"type": "object"}}}
    tools.append({"name": name, "inputSchema": schema, "annotations": {"readOnlyHint": name not in ("biomcp", "call_tool")}})
for line in sys.stdin:
    message = json.loads(line)
    if message.get("method") == "tools/list":
        result = {"tools": tools}
    elif message.get("method") == "tools/call":
        reply = ({"tools": [{"name": "trial"}]} if message["params"]["name"] == "search_tools"
                 else {"status": "complete", "result": {"items": [{}]}})
        result = {"structuredContent": reply}
    else:
        continue
    print(json.dumps({"jsonrpc": "2.0", "id": message["id"], "result": result}), flush=True)
"""

DISCOVERY_RS = """const NAME: &str = "search_tools";
pub(super) const DISPATCH: &str = "call_tool";
pub(super) fn tools(read_only: bool) -> Vec<Value> {
    vec![
        search_tool(),
        protocol::named_tool("Call Tool", json!({"name": DISPATCH, "annotations": read_only})),
    ]
}
pub(super) fn target() {}
fn search_tool() -> Value {
    protocol::named_tool("Find Tools", json!({"name": NAME, "annotations": true}))
}
pub(super) fn call() {}
"""

CONFIG_FILE_RS = """fn diagnose(mut map: Map) {
    let _ = take(&mut map, "format");
    let _ = map.remove("ncbi_email");
}
"""


def write_file(root, relpath, content):
    path = root / relpath
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")
    return path


def replace_block(text, start, end, generated):
    return text.split(start, 1)[0] + generated + text.split(end, 1)[1]


def build_fixture(root):
    """Build a minimal, valid repository tree that passes check_docs.check(root)."""
    commercial = {"disable_sources": ["noncommercial", "licensed"]}
    readme_examples = [
        ["get", "gene", "KRAS"],
        ["search", "gene", "-q", "KRAS"],
        ["get", "drug", "imatinib"],
        ["health"],
    ]
    write_file(
        root,
        "README.md",
        "# BioMCP\n\n```sh\n"
        + "\n".join("biomcp " + " ".join(cmd) for cmd in readme_examples)
        + "\n```\n\nSee [upgrade](docs/upgrade.md).\n",
    )
    write_file(root, "CHANGELOG.md", "# Changelog\n\nSee [upgrade](docs/upgrade.md).\n")
    write_file(
        root,
        "docs/configuration.md",
        "# Configuration\n\n## Local source exclusions\n\n```json\n"
        + json.dumps(commercial)
        + "\n```\n",
    )
    write_file(
        root,
        "site/src/content/docs/reference/settings.md",
        "| Key | Meaning |\n| --- | --- |\n| `format` | Output format |\n| `ncbi_email` | Contact |\n",
    )
    write_file(
        root,
        "docs/upgrade.md",
        "| 0.9 command | 1.0 |\n| --- | --- |\n"
        "| `search gene` | `biomcp search gene` |\n"
        "| `gene definition` | `biomcp get gene` |\n"
        "| `health` | `biomcp health` |\n",
    )
    write_file(
        root,
        "docs/reference/commands.md",
        "# Commands\n\n## biomcp search gene\n\n## biomcp get gene\n\n## biomcp health\n",
    )
    tool_lines = [
        f"- `{tool}`: " + '`{"action":"get","get":{"id":"BRAF"}}`'
        for tool in sorted(ENTITY_TOOLS)
    ]
    compact_lines = [
        '1. Call `search_tools` with `{"query":"trial"}`.',
        '2. Call `search_tools` with `{"query":"gene"}`.',
        '3. Call `call_tool` with `{"name":"gene","arguments":{"action":"get","get":{"id":"BRAF"}}}`.',
    ]
    write_file(
        root,
        MCP_REFERENCE,
        "# MCP Tools\n\n" + "\n".join(tool_lines) + "\n\n" + "\n".join(compact_lines) + "\n",
    )
    retired_rows = [
        "| Old tool | New tool | Action |",
        "| --- | --- | --- |",
        *[
            f"| `{old}` | `{'none' if old == 'biomcp_reference' else 'gene'}` | `{'none' if old == 'biomcp_reference' else 'get'}` |"
            for old in sorted(RETIRED_TOOLS)
        ],
    ]
    write_file(
        root,
        "release/notes.md",
        "# Notes\n\n<!-- retired-tools:start -->\n"
        + "\n".join(retired_rows)
        + "\n<!-- retired-tools:end -->\n",
    )
    write_file(root, "skills/SKILL.md", "# Skill\n\n```sh\nbiomcp get gene KRAS\n```\n")
    write_file(
        root,
        "sdlc/features.md",
        "gene-get: Retrieve a gene card.\n",
    )
    write_file(
        root,
        "sdlc/planning/architecture.md",
        "# Architecture\n\n## 1. Layers\n\nCheck: `scripts/check_docs.py`.\n",
    )
    write_file(root, "scripts/check_docs.py", "# stub check target\n")
    write_file(
        root,
        "sdlc/planning/parity-0.9.3.json",
        json.dumps({
            "release": "0.9.3",
            "leaves": {
                "search gene": {"options": ["--type"]},
                "gene definition": {"options": []},
                "health": {"options": []},
            },
        }),
    )
    write_file(
        root,
        "sdlc/planning/slices/gene.md",
        f"# Gene\n\n{PARITY_START}\n{PARITY_HEADER}\n"
        "| --- | --- | --- | --- | --- | --- | --- |\n"
        "| `search gene` | Ported or renamed | `--type` | — | — | — | Section 1 replaces this leaf |\n"
        "| `gene definition` | Ported or renamed | — | — | — | — | Section 1 replaces this leaf |\n"
        "| `health` | Ported or renamed | — | — | — | — | Section 1 replaces this leaf |\n"
        f"{PARITY_END}\n",
    )
    write_file(root, "ROADMAP.md", f"# Roadmap\n\n{table(root)}\n")
    write_file(root, "sdlc/planning/upgrade.md", f"# Upgrade\n\n{upgrade(root)}\n")
    write_file(
        root,
        "tests/cases/readme/examples.yaml",
        json.dumps({
            "replay": "readme/examples",
            "config": commercial,
            "steps": [{"run": cmd, "expect": {"/status": "complete"}} for cmd in readme_examples],
        }),
    )
    write_file(
        root,
        "tests/cases/drug/help.yaml",
        json.dumps({
            "steps": [
                {"run": ["help", "search", "drug"], "max_bytes": 8000, "full_output_bytes": True},
                {"run": ["help", "get", "drug"], "max_bytes": 8000, "full_output_bytes": True},
            ]
        }),
    )
    write_file(
        root,
        "manifest.json",
        json.dumps({
            "description": "Biomedical evidence retrieval and local sync.",
            "tools": [
                {"name": "search_tools", "description": "Find tools."},
                {"name": "call_tool", "description": "Run a tool."},
            ],
        }),
    )
    write_file(
        root,
        "server.json",
        json.dumps({
            "name": "io.github.genomoncology/biomcp",
            "title": "BioMCP",
            "description": "Biomedical evidence retrieval and local sync.",
            "remotes": [{"type": "streamable-http", "url": "https://example.org/mcp"}],
        }),
    )
    write_file(root, "site/src/content/docs/index.mdx", '<Address url="https://example.org/mcp" />\n')
    write_file(
        root,
        ".claude-plugin/marketplace.json",
        json.dumps({
            "plugins": [{"name": "biomcp", "description": "Biomedical evidence retrieval and local sync."}]
        }),
    )
    write_file(root, "crates/biomcp/src/mcp/discovery.rs", DISCOVERY_RS)
    write_file(root, "crates/biomcp/src/config/file.rs", CONFIG_FILE_RS)
    return root


class DocsContracts(unittest.TestCase):
    def test_cli_skill_description(self):
        skill = (ROOT / "skills/SKILL.md").read_text()
        description = re.search(r"^description: (.+)$", skill.split("---")[1], re.M)[1]
        for term in ("genes", "variants", "drugs", "diseases", "literature", "clinical trials",
                     "FDA regulatory tables", "labels", "approvals"):
            with self.subTest(term=term):
                self.assertIn(term, description)

    def make_root(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        return build_fixture(Path(temporary.name))

    def assert_fails(self, fn, expected, *args):
        with self.assertRaises(ValueError) as context:
            fn(*args)
        self.assertIn(expected, str(context.exception))

    def test_minimal_fixture_passes_in_process_and_cli(self):
        root = self.make_root()
        check_docs.check(root)
        result = subprocess.run(
            [sys.executable, str(ROOT / "scripts/check_docs.py"), "--root", str(root)],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_registry_entry(self):
        root = self.make_root()
        path = root / "server.json"
        original = path.read_text()
        # Code points, not UTF-16 units or bytes: 50 of each is 100 code points, 150 UTF-16 units, 300 bytes.
        at_limit = "é😀" * 50
        cases = (
            ("description", at_limit, None),
            ("title", at_limit, None),
            ("description", at_limit + "é", "server.json: description is 101 characters"),
            ("title", at_limit + "é", "server.json: title is 101 characters"),
            ("name", "io.github.x/" + "a" * 189, "server.json: name is 201 characters"),
            ("description", "", "server.json: description is 0 characters"),
            ("description", None, "server.json: description must be a string"),
            ("remotes", None, "server.json: remotes must be"),
            ("remotes", [], "server.json: remotes must be"),
            ("remotes", [{"type": "sse", "url": "https://example.org/mcp"}], "server.json: remotes must be"),
            ("remotes", [{"type": "streamable-http", "url": "https://example.org/x"}], "server.json: remotes must be"),
        )
        for field, value, error in cases:
            manifest = json.loads(original)
            if value is None:
                del manifest[field]
            else:
                manifest[field] = value
            path.write_text(json.dumps(manifest))
            if error is None:
                check_docs.check(root)
            else:
                self.assert_fails(check_docs.check, error, root)

    def test_drug_help_ceilings(self):
        root = self.make_root()
        path = root / "tests/cases/drug/help.yaml"
        case = json.loads(path.read_text())
        for step in case["steps"]:
            ceiling = step["max_bytes"]
            for invalid in (9_001, None):
                step["max_bytes"] = invalid
                path.write_text(json.dumps(case))
                self.assert_fails(check_docs.drug_help_ceilings, "ceiling of at most 9,000", root)
            step["max_bytes"] = ceiling
            step["full_output_bytes"] = False
            path.write_text(json.dumps(case))
            self.assert_fails(check_docs.drug_help_ceilings, "full-output max_bytes", root)
            step["full_output_bytes"] = True

    def test_help_report_preserves_cases(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / "tests/cases/drug/help.yaml"
            path.parent.mkdir(parents=True)
            original = json.dumps({"steps": [{
                "run": ["help", "get", "drug"],
                "max_bytes": 100,
                "max_tokens": 25,
                "expect": {"/result/description": "Required wording"},
            }]}).encode()
            path.write_bytes(original)
            binary = root / "fake-biomcp"
            binary.write_text(
                "#!/usr/bin/env python3\n"
                "print('{\"result\":{\"commands\":[],\"description\":\"Unexpected wording\"}}')\n"
            )
            binary.chmod(0o755)
            result = subprocess.run(
                [sys.executable, str(ROOT / "scripts/refresh_help_cases.py"), str(binary)],
                cwd=root, capture_output=True, text=True, check=False,
            )
            self.assertEqual(result.returncode, 0, result)
            self.assertEqual(path.read_bytes(), original)
            self.assertIn("bytes  help get drug", result.stdout)

    def test_readme_architecture_skill_and_features(self):
        root = self.make_root()
        readme = root / "README.md"
        original_readme = readme.read_text()
        readme.write_text(original_readme.replace("get gene KRAS", "get gene INVENTED"))
        self.assert_fails(check_docs.check, "README examples differ", root)
        readme.write_text(original_readme + "\nSee [internal](sdlc/plan.md).\n")
        self.assert_fails(check_docs.reader_upgrade_links, "public upgrade guide", root)
        readme.write_text(original_readme)

        architecture = root / "sdlc/planning/architecture.md"
        original_architecture = architecture.read_text()
        architecture.write_text(original_architecture + "\n## Planted rule\n\nCheck: `scripts/missing_check.py`.\n")
        self.assert_fails(check_docs.architecture, "architecture names a missing check file", root)
        architecture.write_text(original_architecture + "\n## Planted rule\n\nA rule without enforcement.\n")
        self.assert_fails(check_docs.architecture, "architecture section lacks a check", root)
        architecture.write_text(original_architecture)

        guide = root / "skills/SKILL.md"
        original_guide = guide.read_bytes()
        guide.write_text("```sh\nbiomcp get trial NCT00000000\n```\n")
        self.assert_fails(check_docs.check_skill_examples, "agent skill example has no successful replay case",
                          root, guide.read_text())
        guide.write_bytes(b"x" * 4_600)
        check_docs.check(root)
        guide.write_bytes(b"x" * 4_601)
        self.assert_fails(check_docs.check, "agent skill exceeds 4,600 bytes", root)
        guide.write_bytes(original_guide)

        features = root / "sdlc/features.md"
        original_features = features.read_text()
        features.write_text(
            original_features + "\nmissing: A caller sees a result. Cases: `tests/cases/missing/*.yaml`.\n"
        )
        self.assert_fails(check_docs.check, "invalid or duplicate feature line", root)
        features.write_text(original_features)

    def test_parity_ledger_and_upgrade_accounting(self):
        root = self.make_root()
        roadmap = root / "ROADMAP.md"
        original_roadmap = roadmap.read_text()
        roadmap.write_text(original_roadmap.replace("| Ported or renamed |", "| Invented outcome |", 1))
        self.assert_fails(check_docs.check, "parity table differs", root)
        roadmap.write_text(original_roadmap)

        slice_path = root / "sdlc/planning/slices/gene.md"
        original_slice = slice_path.read_text()
        note = root / "sdlc/planning/upgrade.md"
        original_note = note.read_text()
        for outcome in ("Deferred by ruling", "Dropped by ruling"):
            slice_path.write_text(original_slice.replace(
                "| `health` | Ported or renamed |", f"| `health` | {outcome} |", 1
            ))
            roadmap.write_text(replace_block(original_roadmap, LEDGER_START, LEDGER_END, table(root)))
            note.write_text(replace_block(original_note, UPGRADE_START, UPGRADE_END, upgrade(root)))
            self.assert_fails(check_docs.check, "appears in command reference", root)
        slice_path.write_text(original_slice)
        roadmap.write_text(original_roadmap)
        note.write_text(original_note)

        note.write_text(original_note.replace("`gene definition`", "`gene invented`", 1))
        self.assert_fails(check_docs.check, "upgrade commands differ", root)
        note.write_text(original_note)

        slice_path.write_text(original_slice.replace("Section 1 replaces this leaf", "Section 1 removes this leaf", 1))
        self.assert_fails(check_docs.check, "upgrade commands differ", root)
        slice_path.write_text(original_slice)

        for changed, expected in (
            (original_slice.replace("`search gene` | Ported", "`search invented` | Ported", 1),
             "unknown inventory leaf"),
            (original_slice.replace("| `search gene` | Ported or renamed | `--type`",
                                    "| `search gene` | Ported or renamed | `--invented`", 1),
             "unknown option"),
            ("\n".join(line for line in original_slice.split("\n")
                       if not line.startswith("| `gene definition` |")),
             "parity table differs"),
        ):
            self.assertNotEqual(changed, original_slice, expected)
            slice_path.write_text(changed)
            self.assert_fails(check_docs.check, expected, root)
        slice_path.write_text(original_slice)

        upgrade_doc = root / "docs/upgrade.md"
        upgrade_doc.write_text(upgrade_doc.read_text().replace("| `health` | `biomcp health` |\n", ""))
        self.assert_fails(check_docs.reader_upgrade_links, "missing 0.9 commands", root)

    def test_internal_names_and_ncit_examples(self):
        root = self.make_root()
        readme = root / "README.md"
        original_readme = readme.read_text()
        folder = "work" + "space"  # split so this file passes the check it tests
        for planted in (f"cd ~/{folder}/biomcp\n", f"cp $HOME/{folder}/t/x .\n"):
            readme.write_text(original_readme + planted)
            with self.assertRaises(ValueError) as context:
                check_docs.internal_names(root)
            self.assertIn("README.md:", str(context.exception))
            self.assertIn("workspace path", str(context.exception))
        readme.write_text(original_readme)

        record = root / "sdlc/planning/upgrade.md"
        original_record = record.read_text()
        record.write_text(original_record + f"Evidence at ~/{folder}/data/x.\n")
        self.assert_fails(check_docs.internal_names, "sdlc/planning/upgrade.md:", root)

        # A made-up machine name joins the hashed set, so this test names no real machine.
        machine = "planted" + "host"
        token = check_docs.digest(machine)
        check_docs.INTERNAL_WORDS.add(token)
        try:
            record.write_text(original_record + f"Ran on {machine}.\n")
            self.assert_fails(check_docs.internal_names, "sdlc/planning/upgrade.md:", root)
            record.write_text(original_record)
            check_docs.internal_names(root)
        finally:
            check_docs.INTERNAL_WORDS.discard(token)

        readme.write_text(original_readme + "See https://example.org/home/about and /home/runner/work.\n")
        check_docs.internal_names(root)
        readme.write_text(original_readme)

        # An NCIt example without its disease fails; with it, it passes (1007).
        cautions = write_file(root, "docs/cautions.md", "NCI needs NCIt codes such as C3224.\n")
        self.assert_fails(check_docs.ncit_examples, "docs/cautions.md:1: NCIt example C3224", root)
        cautions.write_text("Use --condition-id NCIT:C3224 (melanoma), or MedGen:C2676676.\n")
        check_docs.ncit_examples(root)
        cautions.write_text("NCI needs NCIt codes such as C9120 (pancreatic ductal adenocarcinoma).\n")
        self.assert_fails(check_docs.ncit_examples, "NCIt example C9120", root)
        cautions.unlink()

        schema = write_file(root, "crates/biomcp-types/schemas/option-message-test.json",
                            '{\n  "pattern": "^Use NCIT:C3224$"\n}\n')
        self.assert_fails(check_docs.ncit_examples, "option-message-test.json:2: NCIt example C3224", root)
        schema.write_text(json.dumps({"pattern": r"^Use NCIT:C3224 \(melanoma\)$"}, indent=2))
        check_docs.ncit_examples(root)

    def test_commercial_setup_and_config_keys(self):
        root = self.make_root()
        readme = root / "README.md"
        original_readme = readme.read_text()
        config = root / "docs/configuration.md"
        original = config.read_text()
        readme.write_text(original_readme + '\n```json\n{"format": "md"}\n```\n')
        config.write_text('```json\n{"format": "md"}\n```\n\n' + original)
        check_docs.check(root)
        readme.write_text(original_readme)

        config.write_text(original.replace('["noncommercial", "licensed"]', '["noncommercial"]', 1))
        self.assert_fails(check_docs.check, "commercial setup differs", root)
        for changed in (
            original.replace("## Local source exclusions", "## Local source choices", 1),
            original.replace('```json\n{"disable_sources": ["noncommercial", "licensed"]}\n```', "", 1),
            original.replace('```json\n{"disable_sources": ["noncommercial", "licensed"]}\n```',
                             "```json\n{invalid}\n```", 1),
        ):
            config.write_text(changed)
            self.assert_fails(check_docs.commercial_setup, "local source exclusions", root)
        config.write_text(original)

        settings = root / "site/src/content/docs/reference/settings.md"
        original_settings = settings.read_text()
        for changed in (
            re.sub(r"(?m)^\| `ncbi_email` \|.*\n", "", original_settings, count=1),
            original_settings.replace("| `format` |", "| `format`, `invented_key` |", 1),
        ):
            settings.write_text(changed)
            self.assert_fails(check_docs.config_keys, "configuration keys differ", root)

    def test_retired_tools_examples_manifest_and_read_only(self):
        root = self.make_root()
        readme = root / "README.md"
        original_readme = readme.read_text()
        notes = root / "release/notes.md"
        original_notes = notes.read_text()
        for path, text in ((readme, original_readme), (notes, original_notes)):
            path.write_text(text + "\nCall get_gene for a gene.\n")
            self.assert_fails(check_docs.retired, "retired tool name get_gene", root)
            path.write_text(text)

        notes.write_text(re.sub(r"(?m)^\| `search_gene` \|.*\n", "", original_notes, count=1))
        self.assert_fails(check_docs.retired, "does not list every retired tool name", root)
        notes.write_text(original_notes)

        reference = root / MCP_REFERENCE
        original_reference = reference.read_text()
        example = '`{"action":"get","get":{"id":"BRAF"}}`'
        self.assertIn(example, original_reference)
        reference.write_text(original_reference.replace(example, '`{"action":"get","id":"BRAF"}`', 1))
        self.assert_fails(check_docs.example_calls, "not an action with one object", root)
        reference.write_text(original_reference)

        server = root / "fake-biomcp"
        actions = sorted({row[2] for row in check_docs.mapping(root)} - {"none"})
        server.write_text(FAKE_SERVER % (repr(actions), repr(sorted(ENTITY_TOOLS | SHARED_TOOLS))))
        server.chmod(0o755)
        check_docs.validate_examples(root, server)

        for filename, tool_name in (("manifest.json", None), ("server.json", None), ("manifest.json", "call_tool"),
                                    (".claude-plugin/marketplace.json", "biomcp")):
            path = root / filename
            original = path.read_text()
            package = json.loads(original)
            listed = package.get("tools", package.get("plugins"))
            target = next(tool for tool in listed if tool["name"] == tool_name) if tool_name else package
            target["description"] = "Read-only biomedical evidence retrieval."
            path.write_text(json.dumps(package))
            self.assert_fails(check_docs.validate_examples, f"{filename}: read-only description conflicts", root, server)
            path.write_text(original)

        reference.write_text(original_reference.replace(example, '`{"action":"get","get":{"id":5}}`', 1))
        self.assert_fails(check_docs.validate_examples, "fails its schema", root, server)
        reference.write_text(original_reference.replace(example, '`{"action":"fetch","fetch":{"id":"BRAF"}}`', 1))
        self.assert_fails(check_docs.validate_examples, "does not offer", root, server)
        reference.write_text(original_reference)

        manifest = root / "manifest.json"
        original_manifest = manifest.read_text()
        manifest.write_text(original_manifest.replace('"name": "call_tool"', '"name": "run_tool"', 1))
        self.assert_fails(check_docs.check_manifest_tools, "desktop manifest tools differ", root)

    def test_typed_catalog_ceiling(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            reference = root / MCP_REFERENCE
            reference.parent.mkdir(parents=True)
            reference.write_text("## Tool modes\n\n| `trial` | Trial | `search` |\n")
            tool = {"name": "trial", "description": "", "inputSchema": {"properties": {"action": {}, "search": {}}}}
            tools = [tool]
            catalog = {"tools": tools, "_meta": {"biomcp/catalogBudget": {"definitionBytes": 1024}}}
            ceiling = catalog_ceiling(catalog)
            available = 1024 - compact_bytes(tools)
            tool["description"] = "x" * (available - 1)
            check_configuration_catalog(root, tools, compact_bytes(tools), ceiling)
            tool["description"] += "x"
            check_configuration_catalog(root, tools, compact_bytes(tools), ceiling)
            tool["description"] += "x"
            with self.assertRaises(SystemExit) as context:
                check_configuration_catalog(root, tools, compact_bytes(tools), ceiling)
            self.assertIn("1,025 bytes, over the 1,024-byte ceiling", str(context.exception))


if __name__ == "__main__":
    unittest.main()
