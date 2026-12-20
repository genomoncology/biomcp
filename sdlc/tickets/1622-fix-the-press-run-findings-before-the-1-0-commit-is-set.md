# 1622 — Fix the press-run findings before the 1.0 commit is set

Status: OPEN.

Fix three things the 1.0 press-question runs showed, and confirm one intermittent test, before the release commit is set. Base on biomcp-redux main after 1621 lands (if it hasn't landed when you start, base on ticket/1621-final at cab4ae2d4 and rebase after).

A. Symptoms to diseases on the command line.
- The installed skill (crates/biomcp/src/skill/…/SKILL.md and whatever generates it) never says how to go from signs or symptoms to diseases. Add one short line: `search phenotype TEXT` gives HPO IDs; `search disease --source hpo --phenotype HP:… --phenotype HP:…` lists diseases annotated with all of them, with genes. Keep the skill within its size checks.
- `biomcp search disease "limb-girdle weakness, high creatine kinase and cardiomyopathy"` finds nothing and offers no next step. When a disease text search matches nothing, add to its notice (and `next`, if the reply format allows a next step here) the route for signs: look up HPO IDs with search phenotype, then search disease --source hpo --phenotype. MCP and CLI both. Don't change replies that found something.
- Test: a recorded case for that zero-match search that requires the next step; a skill check that the route is present.

B. Say what drug label search can't do.
- In the drug docs and in `search drug` help: label text search covers the whole label (it cannot be limited to the boxed warning), and --mechanism-of-action matches exact wording (for example "Janus kinase" does not find Jakafi, whose label says "Janus Associated Kinases").
- Test: the docs check holds it.

C. Nameless label rows.
- `biomcp search drug --mechanism-of-action "Janus kinase" --source openfda-label --application-type nda --limit 50` returns five rows with no name: generic tofacitinib labels whose openfda block is empty. Say so in the row, the way application_type_status: "not-stated" is said. Use a field like name_status: "not-stated", or whatever the existing pattern is. Update the schema and the schema-release-exact data.
- Do not guess a name from spl_product_data_elements.
- Test: a recorded case with one of these labels (set ID 0fd4f3cc-409a-4609-affc-29947714461e).

D. Confirm the cause of the intermittent label-history result.
- tests/cases/drug/label-currency-history.yaml once got first.approved 2020-12-01 instead of 2020-09-04 (gate m5:3168), then passed.
- Hypothesis: reading the 2020-09-04 label PDF hit its deadline under load. settle() then skipped it as a gap and took the related Type 9 application NDA214701 (2020-12-01) as first, marked on_or_before.
- Prove or disprove it by forcing that read to time out or fail in a test.
- If proved: make the case deterministic under load (for example, replays not subject to the wall-clock deadline, or a generous one) and add a case requiring that an unread earlier version never yields an unqualified first date.
- If disproved: find the real cause and fix it.
- Report which it was.

General rules:
- Root cause, clean fix, outside-in tests.
- Builds and tests only through quick or relay-job on the M5 or Blue, never on the Beelink.
- Public files name no private projects, machines or paths.
- Imperative commit subjects, no attribution.
- Push after each fix and hand off with commits and job numbers.
