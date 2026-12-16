"""Check that a change's paths choose its checks by scripts/check-paths.json (1453)."""
import contextlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
import check_paths  # noqa: E402
import landing_gate  # noqa: E402

RULES = json.loads((ROOT / check_paths.MAP).read_text())
HANDOFF = (*landing_gate.HANDOFF_PRECHECKS, *(stage for stage, at in landing_gate.LANDING if at))
LANDING = tuple(stage for stage, _ in landing_gate.LANDING)


def fresh():
    """Forget what earlier tests read, since each test reads its own tree."""
    for cached in (check_paths.replay_folders, check_paths.adapter_text, check_paths.family_text,
                   check_paths.family_reference):
        cached.cache_clear()


def quiet(function, *args):
    with contextlib.redirect_stdout(io.StringIO()):
        return function(*args)


class Rules(unittest.TestCase):
    def test_every_check_the_map_names_is_a_gate_stage(self):
        known = {*LANDING, *landing_gate.HANDOFF_PRECHECKS, 'reach-check', landing_gate.DOCS_TESTS,
                 'cases-protocol', check_paths.EVERYTHING}
        for group, members in RULES['groups'].items():
            self.assertEqual(set(members) - known, set(), group)
        for rule in RULES['rules']:
            for check in rule['checks']:
                kind = check.partition(':')[0]
                self.assertTrue(check in known or check in RULES['groups'] or kind in ('cases-in', 'cases-using', 'cases-for'),
                                f"{rule['why']}: unknown check {check}")

    def test_a_path_no_rule_matches_runs_everything(self):
        for path in ('crates/biomcp-types/src/lib.rs', 'crates/biomcp-adapters/src/lib.rs', 'Makefile',
                     'tests/replies/gene/main/hgnc/a.json', 'skills/SKILL.md'):
            self.assertIsNone(check_paths.checks([path], RULES), path)
        # One unmatched path among narrow ones still runs everything.
        self.assertIsNone(check_paths.checks(['sdlc/tickets/1-a.md', 'Makefile'], RULES))

    def test_plans_and_docs_run_no_build_at_handoff(self):
        self.assertEqual(check_paths.checks(['sdlc/tickets/1453-a.md', 'sdlc/records/a.md'], RULES), set())
        self.assertEqual(check_paths.checks(['docs/cautions.md'], RULES), {'first-read-check', 'docs-tests'})
        for path in ('sdlc/features.md', 'docs/reference/commands.md', 'crates/biomcp-adapters/src/mapped/a.rs'):
            self.assertIsNone(check_paths.checks([path], RULES), path)

    def test_the_site_and_the_text_it_generates_pages_from_run_the_site_build(self):
        for path in ('site/src/data/source-cautions.md', 'README.md', 'docs/upgrade.md',
                     'sdlc/planning/upgrade.md', 'crates/biomcp-types/schemas/gene-card.json'):
            self.assertIn('site-build', check_paths.checks([path], RULES), path)
        for path in ('crates/biomcp-adapters/src/hpa/decl.rs', 'crates/biomcp-query/src/gene.rs',
                     'tests/cases/gene/braf.yaml', 'sdlc/planning/architecture.md'):
            self.assertNotIn('site-build', check_paths.checks([path], RULES), path)

    def test_a_family_module_runs_its_cases_and_modules_no_family_owns_run_everything(self):
        def checks(path):
            return check_paths.checks([path], RULES)
        for path in ('crates/biomcp-query/src/adverse_event.rs', 'crates/biomcp-query/src/adverse_event/oversize.rs',
                     'crates/biomcp-types/src/adverse_event/query.rs',
                     'crates/biomcp/tests/runner/faers_search.rs', 'crates/biomcp/tests/runner/faers_search/oversize.rs',
                     'crates/biomcp/tests/runner/maude_budget.rs', 'crates/biomcp/tests/runner/faers_names/drugs.rs'):
            chosen = checks(path)
            self.assertLessEqual({*RULES['groups']['rust'], 'cases-for:adverse_event'}, chosen, path)
            self.assertNotIn('cases', chosen, path)
        # MAUDE reports are their own module, read by the adverse-event command.
        self.assertIn('cases-for:adverse_event_maude', checks('crates/biomcp-query/src/adverse_event_maude/rows.rs'))
        self.assertEqual(RULES['families']['adverse_event_maude'], 'adverse-event')
        self.assertIn('cases-for:cell_line', checks('crates/biomcp-types/src/cell_line/mod.rs'))
        self.assertIn('cases-for:drug', checks('crates/biomcp/tests/runner/drug_label/names.rs'))
        self.assertIn('cases-for:variant', checks('crates/biomcp/tests/runner/variant_population_ids.rs'))
        self.assertIn('cases-for:trial', checks('crates/biomcp/tests/runner/nci/get.rs'))
        # Modules every family shares, family files in shared folders and modules no family is named for.
        for path in ('crates/biomcp-query/src/run.rs', 'crates/biomcp-query/src/context.rs',
                     'crates/biomcp-query/src/store/pool.rs', 'crates/biomcp-query/src/nci_search.rs',
                     'crates/biomcp-query/src/new_module.rs', 'crates/biomcp-types/src/query/trial.rs',
                     'crates/biomcp-types/src/response/gene.rs', 'crates/biomcp/tests/runner/mod.rs',
                     'crates/biomcp/tests/runner/case_main.rs', 'crates/biomcp/tests/runner/typed_dispatch.rs',
                     'crates/biomcp/tests/runner/oncokb.rs', 'crates/biomcp/tests/runner/vaers.rs',
                     'crates/biomcp/tests/runner/pathway_budgets.rs', 'crates/biomcp/src/save/trial.rs'):
            self.assertIsNone(checks(path), path)

    def test_the_family_map_names_each_command_and_a_module_that_exists(self):
        table = (ROOT / 'crates/biomcp-types/src/query/commands.rs').read_text()
        commands = set(re.findall(r'^\s+"(?:get|search)", "([a-z-]+)", [A-Z]', table, re.M))
        self.assertEqual(set(RULES['families'].values()), commands)
        for module, command in RULES['families'].items():
            self.assertTrue(module.startswith(command.replace('-', '_')), module)
            self.assertTrue(any((ROOT / root / module).is_dir() or (ROOT / root / f'{module}.rs').is_file()
                                for root in (check_paths.QUERY, check_paths.TYPES)), module)

    def test_the_code_running_a_yaml_case_uses_no_runner_module_a_family_owns(self):
        # So a family's runner module can break only trials, which every narrowed run runs; a module
        # this code reaches runs everything. The trace follows whole modules, from what the runner's
        # mod.rs uses outside the functions that list trials.
        runner = ROOT / 'crates/biomcp/tests/runner'
        modules = {path.stem for path in runner.glob('*.rs')} | {path.name for path in runner.iterdir() if path.is_dir()}
        owned = {path.stem for path in runner.glob('*.rs')
                 if check_paths.checks([path.relative_to(ROOT).as_posix()], RULES) is not None}
        self.assertGreater(len(owned), 50)

        def text(module):
            files = [runner / f'{module}.rs'] if (runner / f'{module}.rs').is_file() else []
            return '\n'.join(path.read_text() for path in [*files, *sorted((runner / module).rglob('*.rs'))])

        def named(code):
            found = set(re.findall(r'\b(?:super|runner)::(\w+)', code))
            for group in re.findall(r'\b(?:super|runner)::\{([^;]*)\}', code):
                found |= set(re.findall(r'(?:^|[{,])\s*(\w+)', group))
            return found & modules

        main = re.sub(r'^.*\bmod \w+;.*$', '', (runner / 'mod.rs').read_text(), flags=re.M)
        main = re.sub(r'^( *)(?:pub(?:\([^)]*\))? )?fn \w*trials\b.*?^\1\}$', '', main, flags=re.M | re.S)
        pending = [*(set(re.findall(r'\b(\w+)::', main)) & modules), 'case_main']
        self.assertLessEqual({'case_data', 'sequence'}, set(pending))
        reached = set()
        while pending:
            module = pending.pop()
            if module not in reached:
                reached.add(module)
                pending.extend(named(text(module)) - reached)
        self.assertIn('execution', reached)
        self.assertEqual(reached & owned, set())

    def test_one_adapter_runs_its_cases_the_lints_and_the_guards(self):
        chosen = check_paths.checks(['crates/biomcp-adapters/src/hpa/map.rs'], RULES)
        self.assertLessEqual({*RULES['groups']['rust'], 'cases-using:hpa'}, chosen)
        self.assertNotIn('cases', chosen)
        self.assertNotIn('cases-protocol', chosen)
        self.assertNotIn('site-build', chosen)
        self.assertIn('reach-check', check_paths.checks(['crates/biomcp-adapters/src/civic/mod.rs'], RULES))
        # The program embeds case calls as help examples, so a case change runs every case.
        chosen = check_paths.checks(['tests/cases/gene/braf.yaml'], RULES)
        self.assertIn('cases', chosen)
        self.assertNotIn('site-build', chosen)
        self.assertEqual(quiet(check_paths.split, chosen, RULES)[1], None)


class Cases(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(temporary.name)
        fresh()
        self.addCleanup(fresh)
        files = {
            'tests/cases/gene/hpa.yaml': '{"steps": [{"run": ["get", "gene", "BRAF", "--source", "hpa"]}]}',
            'tests/cases/gene/replayed.yaml': 'replay: gene/main\nsteps: []\n',
            'tests/cases/drug/label.yaml': '{"replay": "drug/label", "steps": []}',
            'tests/cases/trial/indented.yaml': '{\n  "replay": "trial/x",\n  "steps": []\n}',
            'tests/cases/variant/allele.yaml': '{"expect": {"/sources/0/source": "car"}}',
            'tests/cases/schema/words.yaml': '{"run": ["schema"], "note": "emails"}',
            'tests/replies/gene/main/clingen/a.json': '{}',
            'tests/replies/drug/label/openfda-label/b.json': '{}',
            'tests/replies/trial/x/ctgov/c.json': '{}',
            'tests/cases/local/corroborated.yaml': '{"steps": [{"run": ["get", "variant", "x", "--source", "myvariant"]}]}',
            'crates/biomcp-adapters/src/clinvar/mod.rs': 'pub fn reference_agrees() {}',
            'crates/biomcp-adapters/src/myvariant/corroboration.rs': 'crate::clinvar::reference_agrees();',
            'crates/biomcp-adapters/src/decl/mod.rs': 'use crate::clinvar::DECL;',
            'crates/biomcp-adapters/src/hpa/decl.rs': 'use crate::decl::SourceDecl;',
        }
        for name, text in files.items():
            Path(name).parent.mkdir(parents=True, exist_ok=True)
            Path(name).write_text(text)

    def test_case_folders_come_from_case_text_and_replay_folders(self):
        def filters(*checks):
            return check_paths.split(set(checks), RULES)
        protocol = check_paths.PROTOCOL
        # Narrowed adapter/family runs skip protocol trials unless cases-protocol is selected.
        self.assertEqual(filters('cases-using:hpa'), ({'cases'}, ['/gene/']))
        self.assertEqual(filters('cases-using:clingen'), ({'cases'}, ['/gene/']))
        self.assertEqual(filters('cases-using:openfda_label'), ({'cases'}, ['/drug/']))
        self.assertEqual(filters('cases-using:allele_registry'), ({'cases'}, ['/variant/']))
        self.assertEqual(filters('cases-using:ctgov'), ({'cases'}, ['/trial/']))
        self.assertEqual(filters('cases-using:hpa', 'cases-protocol'), ({'cases'}, ['/gene/', protocol]))
        self.assertEqual(filters('cases-protocol'), ({'cases'}, [protocol]))
        # A source name inside a longer word, as ema inside schema, selects nothing.
        self.assertEqual(filters('cases-using:ema', 'fmt'), ({'cases', 'fmt'}, None))
        self.assertEqual(filters('cases-in:drug', 'cases-using:hpa'), ({'cases'}, ['/drug/', '/gene/']))
        self.assertEqual(filters('cases-in:drug', 'cases'), ({'cases'}, None))
        self.assertEqual(filters('fmt'), ({'fmt'}, []))

    def test_an_adapter_selects_the_cases_of_adapters_that_call_its_code(self):
        check_paths.adapter_text.cache_clear()
        # myvariant calls clinvar; the shared decl module does too, but that pulls in no other adapter.
        self.assertEqual(check_paths.users('clinvar', RULES), {'clinvar', 'myvariant'})
        self.assertEqual(check_paths.split({'cases-using:clinvar'}, RULES),
                         ({'cases'}, ['/local/']))
        self.assertEqual(check_paths.users('myvariant', RULES), {'myvariant'})


class Families(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(temporary.name)
        fresh()
        self.addCleanup(fresh)
        files = {
            'crates/biomcp-types/src/lib.rs': 'mod adverse_event;\npub use adverse_event::{\n    AdverseEventSearch,\n    ReportUnit,\n};\n'
                                              'mod pgx;\npub use pgx::*;\n',
            'crates/biomcp-types/src/adverse_event/query.rs': 'pub struct AdverseEventSearch;\npub enum ReportUnit {}\n',
            'crates/biomcp-types/src/pgx/mod.rs': 'pub struct PgxCard;\npub fn pgx_words() {}\n',
            'crates/biomcp-query/src/lib.rs': 'pub mod adverse_event;\nmod drug;\nmod gene;\n',
            'crates/biomcp-query/src/adverse_event.rs': 'pub fn search() {}\n',
            # Diagnostic builds an adverse-event search, through the name the types crate exports.
            'crates/biomcp-query/src/diagnostic/recall.rs': 'biomcp_types::AdverseEventSearch::maude_product();\n',
            # Drug calls gene's code through a grouped path; trial uses an item pgx exports by glob.
            'crates/biomcp-query/src/drug.rs': 'use crate::{\n    gene::named,\n    status,\n};\n',
            'crates/biomcp-query/src/gene.rs': 'pub fn named() {}\n',
            # Protein names gene first in a one-line group, as rustfmt writes a short one.
            'crates/biomcp-query/src/protein.rs': 'use crate::{gene::named, status};\n',
            'crates/biomcp-query/src/trial.rs': 'let card = PgxCard;\n',
            # A function of the same lower-case name is not a use of pgx's.
            'crates/biomcp-query/src/variant.rs': 'pub fn pgx_words() {}\n',
            'crates/biomcp-adapters/src/faers/mod.rs': 'fn unit() -> biomcp_types::ReportUnit {}\n',
            # A shared adapter module runs everything when it changes, so it adds no cases of its own here.
            'crates/biomcp-adapters/src/adverse_event_sources/mod.rs': 'use biomcp_types::AdverseEventSearch;\n',
            'tests/cases/adverse-event/a.yaml': 'steps: [{run: [search, adverse-event, x]}]\n',
            'tests/cases/diagnostic/d.yaml': '{"steps": [{"run": ["get", "diagnostic", "P1"]}]}',
            'tests/cases/mcp/typed.yaml': '{"steps": [{"mcp": {"name": "adverse_event"}}]}',
            'tests/cases/reach/faers.yaml': '{"steps": [{"run": ["search", "x", "--source", "faers"]}]}',
            # The command's name inside a longer hyphenated word is not the command.
            'tests/cases/drug/url.yaml': '{"expect": {"/url": "https://example.org/fda-adverse-event-monitoring"}}',
            'tests/cases/gene/g.yaml': '{"steps": [{"run": ["get", "gene", "BRAF"]}]}',
            'tests/cases/trial/t.yaml': '{"steps": [{"run": ["search", "trial", "-c", "x"]}]}',
            'tests/cases/pgx/p.yaml': '{"steps": [{"run": ["get", "pgx", "x"]}]}',
        }
        for name, text in files.items():
            Path(name).parent.mkdir(parents=True, exist_ok=True)
            Path(name).write_text(text)

    def test_a_family_selects_the_families_and_adapters_whose_code_uses_it(self):
        self.assertEqual(check_paths.family_users('adverse_event', RULES), ({'adverse_event', 'diagnostic'}, {'faers'}))
        self.assertEqual(check_paths.family_users('gene', RULES), ({'gene', 'drug', 'protein'}, set()))
        self.assertEqual(check_paths.family_users('pgx', RULES), ({'pgx', 'trial'}, set()))
        self.assertEqual(check_paths.family_users('variant', RULES), ({'variant'}, set()))

    def test_a_family_runs_its_folder_and_the_folders_whose_cases_name_its_commands(self):
        self.assertEqual(check_paths.split({'cases-for:adverse_event'}, RULES),
                         ({'cases'}, ['/adverse-event/', '/diagnostic/', '/mcp/', '/reach/']))
        self.assertEqual(check_paths.split({'cases-for:adverse_event', 'cases-protocol'}, RULES),
                         ({'cases'}, ['/adverse-event/', '/diagnostic/', '/mcp/', '/reach/', check_paths.PROTOCOL]))
        self.assertEqual(check_paths.split({'cases-for:gene', 'fmt'}, RULES),
                         ({'cases', 'fmt'}, ['/drug/', '/gene/']))
        # A command no case names, of a family no other family uses, cannot be narrowed.
        self.assertEqual(check_paths.split({'cases-for:grant'}, RULES), ({'cases'}, None))


class Stages(unittest.TestCase):
    def setUp(self):
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(ROOT)
        fresh()

    def test_everything_runs_when_no_path_narrows(self):
        self.assertEqual([stage for stage, _ in landing_gate.chosen(LANDING, True, None, None)], list(LANDING))
        # HANDOFF holds both script-tests and release-tests, so docs-tests does not duplicate them.
        self.assertEqual([stage for stage, _ in landing_gate.chosen(HANDOFF, False, None, None)],
                         [landing_gate.DOCS, *HANDOFF])
        self.assertIn('site-build', HANDOFF)
        self.assertNotIn('changed-tool-proofs', HANDOFF)
        self.assertNotIn('lint-tools', HANDOFF)
        # When a branch merge-base is known, secrets scopes to it.
        base = 'a' * 40
        scoped = dict(landing_gate.chosen(HANDOFF, False, None, None, base))
        self.assertEqual(scoped['secrets'], [f'SECRET_SCAN_BASE={base}'])

    def test_narrow_changes_run_their_stages_and_the_cheap_checks_always_run(self):
        def run(paths, listed, landing):
            stages, filters = quiet(check_paths.select, paths)
            return landing_gate.chosen(listed, landing, stages, filters)
        self.assertEqual(run(['sdlc/tickets/1-a.md'], HANDOFF, False), [('docs-text-check', []), ('secrets', [])])
        self.assertEqual(run(['docs/cautions.md'], HANDOFF, False),
                         [('docs-text-check', []), ('docs-tests', []), ('secrets', [])])
        self.assertEqual([stage for stage, _ in run(['docs/cautions.md'], LANDING, True)],
                         ['docs-text-check', 'rights', 'audit', 'secrets', 'docs-tests', 'first-read-check'])
        self.assertEqual([stage for stage, _ in run(['site/src/data/source-cautions.md'], HANDOFF, False)],
                         ['docs-text-check', 'docs-tests', 'secrets', 'site-build'])
        # A ratchet input at landing runs the hygiene wave (including shell-check and fmt) and pre-job;
        # architecture.md does not feed the site.
        self.assertEqual([stage for stage, _ in run(['sdlc/planning/architecture.md'], LANDING, True)],
                         ['docs-text-check', 'rights', 'audit', 'secrets', 'shell-check', 'fmt',
                          'docs-tests', 'pre-job'])
        adapter = dict(run(['crates/biomcp-adapters/src/civic/mod.rs'], HANDOFF, False))
        self.assertEqual(list(adapter), ['docs-text-check', 'fmt', 'ratchets', 'lint-workspace', 'secrets',
                                         'cases', 'changed-library-tests'])
        self.assertEqual(len(adapter['cases']), 1)
        self.assertRegex(adapter['cases'][0], r'^CASE_FILTERS=(/[\w-]+/)( /[\w-]+/)*$')
        self.assertIn('/variant/', adapter['cases'][0])
        self.assertNotIn('protocol', adapter['cases'][0])
        landing = [stage for stage, _ in run(['crates/biomcp-adapters/src/civic/mod.rs'], LANDING, True)]
        narrowed = [stage for stage in LANDING
                    if stage not in ('script-tests', 'ratchets-proofs', 'release-tests', 'site-build')]
        self.assertEqual(landing, [*narrowed[:narrowed.index('cases') + 1], 'reach-check',
                                   *narrowed[narrowed.index('cases') + 1:]])

    def test_one_family_landing_runs_that_familys_cases_and_no_script_or_release_tests(self):
        # The eight paths 1475 changed; its landing gate ran every case, script test and release test (1481).
        paths = ['crates/biomcp-query/src/adverse_event.rs', 'crates/biomcp-query/src/adverse_event/oversize.rs',
                 'crates/biomcp-types/src/adverse_event/query.rs', 'crates/biomcp/tests/runner/faers_search.rs',
                 'crates/biomcp/tests/runner/faers_search/oversize.rs',
                 'sdlc/tickets/1475-faers-adalimumab-suspect-search-never-fails-without-a-cause.md',
                 'site/src/content/docs/sources/faers.mdx', 'site/src/data/source-cautions.md']
        stages, filters = quiet(check_paths.select, paths)
        self.assertEqual(stages, {*RULES['groups']['rust'], 'cases', 'site-build', 'docs-tests'})
        self.assertIn('/adverse-event/', filters)
        self.assertEqual(filters[-1], check_paths.PROTOCOL)
        for other in ('/article/', '/gene/', '/pathway/', '/protein/', '/study/', '/trial/'):
            self.assertNotIn(other, filters)
        self.assertEqual([stage for stage, _ in landing_gate.chosen(LANDING, True, stages, filters)],
                         ['docs-text-check', 'rights', 'audit', 'secrets', 'workflow-lint', 'shell-check', 'fmt',
                          'docs-tests', 'pre-job', 'first-read-check', 'cases', 'changed-tool-proofs',
                          'changed-library-tests', 'changed-schema-release-check', 'site-build'])
        # Without runner/ or site/ edits, a family edit skips both protocol trials and site-build.
        rust_only = ['crates/biomcp-query/src/adverse_event.rs', 'crates/biomcp-types/src/adverse_event/query.rs']
        stages, filters = quiet(check_paths.select, rust_only)
        self.assertNotIn('site-build', stages)
        self.assertNotIn(check_paths.PROTOCOL, filters)

    def test_a_ratchet_list_edit_runs_the_ratchets_and_the_docs_check(self):
        # The fifteen paths 1479 changed; its landing gate ran everything for one line of wrappers.txt (1483).
        paths = ['crates/biomcp-adapters/src/faers/mod.rs', 'crates/biomcp-adapters/src/faers/pages.rs',
                 'crates/biomcp-adapters/src/faers/search.rs', 'crates/biomcp-adapters/src/faers/suspect.rs',
                 'crates/biomcp-adapters/src/maude/search.rs', 'crates/biomcp-query/src/adverse_event.rs',
                 'crates/biomcp-query/src/adverse_event/oversize.rs', 'crates/biomcp-types/src/adverse_event/query.rs',
                 'crates/biomcp/tests/ratchets/content_types/wrappers.txt', 'crates/biomcp/tests/runner/faers_search.rs',
                 'crates/biomcp/tests/runner/faers_search/oversize.rs', 'crates/biomcp/tests/runner/faers_search/pages.rs',
                 'sdlc/tickets/1479-faers-suspect-search-reads-large-candidate-reports-in-pages.md',
                 'site/src/content/docs/sources/faers.mdx', 'site/src/data/source-cautions.md']
        stages, filters = quiet(check_paths.select, paths)
        self.assertEqual(stages, {*RULES['groups']['rust'], 'cases', 'site-build', 'docs-tests'})
        self.assertIn('/adverse-event/', filters)
        self.assertEqual(filters[-1], check_paths.PROTOCOL)
        for other in ('/article/', '/drug/', '/gene/', '/pathway/', '/protein/', '/study/', '/trial/', '/variant/'):
            self.assertNotIn(other, filters)
        self.assertEqual([stage for stage, _ in landing_gate.chosen(LANDING, True, stages, filters)],
                         ['docs-text-check', 'rights', 'audit', 'secrets', 'workflow-lint', 'shell-check', 'fmt',
                          'docs-tests', 'pre-job', 'first-read-check', 'cases', 'changed-tool-proofs',
                          'changed-library-tests', 'changed-schema-release-check', 'site-build'])
        # Every list a ratchet reads runs only the ratchets; ratchet Rust code also runs ratchets-proofs.
        ratchets = ROOT / 'crates/biomcp/tests/ratchets'
        lists = sorted(path.relative_to(ROOT).as_posix() for path in ratchets.rglob('*')
                       if path.is_file() and path.suffix != '.rs')
        self.assertIn('crates/biomcp/tests/ratchets/content_types/wrappers.txt', lists)
        for path in lists:
            self.assertEqual(check_paths.checks([path], RULES), {'ratchets'}, path)
            stages, filters = quiet(check_paths.select, [path])
            self.assertEqual(landing_gate.chosen(HANDOFF, False, stages, filters),
                             [('docs-text-check', []), ('ratchets', []), ('secrets', [])], path)
            self.assertEqual([stage for stage, _ in landing_gate.chosen(LANDING, True, stages, filters)],
                             ['docs-text-check', 'rights', 'audit', 'secrets', 'shell-check', 'fmt', 'pre-job'], path)
        for path in ('crates/biomcp/tests/ratchets/content_types.rs', 'crates/biomcp/tests/ratchets/required/pending.rs',
                     'crates/biomcp/tests/ratchets.rs'):
            stages, filters = quiet(check_paths.select, [path])
            self.assertEqual([stage for stage, _ in landing_gate.chosen(HANDOFF, False, stages, filters)],
                             ['docs-text-check', 'fmt', 'ratchets', 'lint-workspace', 'secrets', 'ratchets-proofs'],
                             path)
            self.assertEqual([stage for stage, _ in landing_gate.chosen(LANDING, True, stages, filters)],
                             ['docs-text-check', 'rights', 'audit', 'secrets', 'shell-check', 'fmt',
                              'pre-job', 'ratchets-proofs'], path)

    def test_script_and_release_tests_run_only_for_the_inputs_they_check(self):
        def chosen(listed, is_landing, *paths):
            stages, filters = quiet(check_paths.select, list(paths))
            return [stage for stage, _ in landing_gate.chosen(listed, is_landing, stages, filters)]
        # Script edits run script-tests (at handoff and landing) without Rust or release-tests.
        for path in ('scripts/check_paths.py', 'scripts/test_trials.py',
                     'scripts/installed_smoke_section.py', 'scripts/test_installed_smoke_section.py',
                     'scripts/test_linux_fixture_cache.py'):
            self.assertEqual(chosen(HANDOFF, False, path), ['docs-text-check', 'secrets', 'script-tests'], path)
            self.assertEqual(chosen(LANDING, True, path),
                             ['docs-text-check', 'rights', 'audit', 'secrets', 'script-tests'], path)
        # Release edits run release-tests; shared release files imported or checked by scripts also run script-tests.
        self.assertEqual(chosen(HANDOFF, False, 'release/install.sh'),
                         ['docs-text-check', 'secrets', 'release-tests'])
        self.assertIn('pre-job', chosen(LANDING, True, 'release/install.sh'))
        self.assertEqual(chosen(HANDOFF, False, 'release/gate.py'),
                         ['docs-text-check', 'secrets', 'script-tests', 'release-tests'])
        for path in ('release/qualification.md', 'release/test_security.py'):
            self.assertEqual(chosen(HANDOFF, False, path),
                             ['docs-text-check', 'secrets', 'script-tests', 'release-tests'], path)
        # Schema release inputs still trigger biomcp-types tests and schema-release-check.
        self.assertEqual(chosen(HANDOFF, False, 'release/schema-reviews.json'),
                         ['docs-text-check', 'secrets', 'release-tests', 'changed-library-tests'])
        self.assertEqual(chosen(LANDING, True, 'release/schema-reviews.json'),
                         ['docs-text-check', 'rights', 'audit', 'secrets', 'release-tests',
                          'changed-library-tests', 'changed-schema-release-check'])
        self.assertIn('changed-schema-release-check', chosen(LANDING, True, 'scripts/schema_release.py'))
        self.assertIn('changed-schema-release-check', chosen(LANDING, True, 'scripts/test_schema_release.py'))
        # scripts/trials.py is imported and executed by release tests.
        self.assertEqual(chosen(HANDOFF, False, 'scripts/trials.py'),
                         ['docs-text-check', 'secrets', 'script-tests', 'release-tests'])
        # First-read scripts and release notes keep first-read-check at landing without slowing handoff.
        for path in ('release/notes.md', 'scripts/docs_recipes.py', 'scripts/check_docs.py'):
            self.assertIn('first-read-check', chosen(LANDING, True, path), path)
            self.assertNotIn('first-read-check', chosen(HANDOFF, False, path), path)
        # Shell scripts and mcp_interop keep pre-job at landing without compiling Rust at handoff.
        for path in ('scripts/coverage.sh', 'scripts/linux_fixture_cache.sh',
                     'scripts/check_shell.py', 'scripts/mcp_interop.py'):
            self.assertEqual(chosen(HANDOFF, False, path), ['docs-text-check', 'secrets', 'script-tests'], path)
            self.assertIn('pre-job', chosen(LANDING, True, path), path)
        # Unmatched root files still run both.
        for path in ('Makefile', 'sdlc/relay.json', 'Cargo.toml'):
            self.assertLessEqual({'script-tests', 'release-tests'}, set(chosen(LANDING, True, path)), path)
        for path in ('crates/biomcp-adapters/src/civic/mod.rs', 'crates/biomcp-query/src/drug/who.rs',
                     'docs/cautions.md', 'site/src/data/source-cautions.md', 'tests/cases/gene/braf.yaml'):
            self.assertEqual({'script-tests', 'release-tests'} & set(chosen(LANDING, True, path)), set(), path)
        # The release gate copies the planning page and the Purple Book seed into its fixtures, and the
        # release notices quote the common-word list's license, so the release tests read all three.
        for path in ('sdlc/planning/slices/gene.md', 'crates/biomcp-adapters/src/purple_book/seed.csv',
                     'crates/biomcp-query/src/drug/common_words.rs'):
            self.assertIn('release-tests', chosen(LANDING, True, path), path)
            self.assertNotIn('script-tests', chosen(LANDING, True, path), path)

    def test_every_script_test_module_is_wired_into_makefile_gates(self):
        # Every scripts/test_*.py suite must run in script-tests, schema-release-check, gate-stage-check, or rights (1550, 1552).
        makefile = (ROOT / 'Makefile').read_text()
        wired = set()
        for target in ('script-tests', 'schema-release-check', 'gate-stage-check', 'rights'):
            recipe = re.search(rf'^{target}:\n((?:\t.*\n)+)', makefile, re.M)
            self.assertIsNotNone(recipe, target)
            wired.update(re.findall(r'scripts/(test_[a-z0-9_]+\.py)', recipe.group(1)))
            wired.update(f'{name}.py' for name in re.findall(r'scripts\.(test_[a-z0-9_]+)', recipe.group(1)))
        on_disk = {path.name for path in (ROOT / 'scripts').glob('test_*.py')}
        self.assertEqual(on_disk - wired, set())

    def test_run_parallel_reports_failures_and_respects_worker_budget(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            passing = root / 'ok.py'
            failing = root / 'fail.py'
            passing.write_text('print("passed output")\n')
            failing.write_text('import sys\nprint("broken detail")\nsys.exit(5)\n')
            env = {**os.environ, 'BIOMCP_JOB_WORKERS': '2'}
            ok = subprocess.run([sys.executable, str(ROOT / 'scripts/run_parallel.py'), str(passing)],
                                env=env, capture_output=True, text=True)
            self.assertEqual(ok.returncode, 0, ok.stdout + ok.stderr)
            self.assertIn(f'script-test {passing} ok', ok.stdout)
            bad = subprocess.run([sys.executable, str(ROOT / 'scripts/run_parallel.py'), str(passing), str(failing)],
                                 env=env, capture_output=True, text=True)
            self.assertEqual(bad.returncode, 5, bad.stdout + bad.stderr)
            self.assertIn(f'script-test {failing} exit=5', bad.stdout)
            self.assertIn('broken detail', bad.stdout)
            self.assertIn(str(failing), bad.stderr)


class Branch(unittest.TestCase):
    def test_the_change_is_head_against_its_merge_base(self):
        with tempfile.TemporaryDirectory() as temporary:
            env = {**os.environ, 'GIT_CONFIG_NOSYSTEM': '1', 'HOME': temporary}
            def git(*args):
                subprocess.run(['git', *args], cwd=temporary, env=env, check=True, capture_output=True)
            def commit(path):
                (Path(temporary) / path).parent.mkdir(parents=True, exist_ok=True)
                (Path(temporary) / path).write_text(path)
                git('add', '.'); git('commit', '-qm', 'Change ' + path)
            git('init', '-q', '-b', 'main')
            git('config', 'user.name', 'Fixture'); git('config', 'user.email', 'fixture@example.invalid')
            commit('README.md')
            git('checkout', '-qb', 'ticket')
            self.addCleanup(os.chdir, os.getcwd())
            self.addCleanup(os.environ.pop, 'CHECK_PATHS_BASE', None)
            os.chdir(temporary)
            # HEAD on its base, as main is at release, and a missing base both run everything.
            for ref in ('main', 'refs/heads/no-such-base'):
                os.environ['CHECK_PATHS_BASE'] = ref
                self.assertIsNone(quiet(check_paths.changed)[1], ref)
            # A branch whose commits undo each other changes nothing, which more likely means a wrong base.
            os.environ['CHECK_PATHS_BASE'] = 'main'
            commit('docs/undone.md'); git('rm', '-q', 'docs/undone.md'); git('commit', '-qm', 'Undo')
            self.assertIsNone(quiet(check_paths.changed)[1])
            commit('docs/a.md')
            # A later change on main is not the branch's.
            git('checkout', '-q', 'main'); commit('site/b.md'); git('checkout', '-q', 'ticket')
            commit('crates/biomcp-adapters/src/hpa/map.rs')
            os.environ['CHECK_PATHS_BASE'] = 'main'
            self.assertEqual(sorted(quiet(check_paths.changed)[1]),
                             ['crates/biomcp-adapters/src/hpa/map.rs', 'docs/a.md'])


if __name__ == '__main__':
    unittest.main()
