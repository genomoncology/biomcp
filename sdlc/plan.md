# Plan: finish BioMCP 1.0

Ticket state lives in Relay; tickets filed before 2026-12-09 and parked for publication (0294, 0401) finish on pm. This plan gives the promises and the order. Earlier versions of this file are in Git.

## Promises

- BioMCP proxies public sources and makes no clinical decisions. A reply that is complete for the wrong thing is a bug (Ian, 2026-12-08).
- The same question gets the same answer (ticket 1405).
- 1.0 is done when the release checks pass and Ian, after the persona run he starts, says it ships. Accuracy and efficiency are judged separately, and any wrong fact counts against us ([how it finishes](decisions/2026-12-20-ian-starts-the-last-persona-run.md)), and BioMCP builds on BioData pinned behind the scenes ([decision](decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md), [how it finishes](decisions/2026-12-09-finish-the-biodata-move-for-1-0.md), [unpublicized for 1.0](decisions/2026-12-14-biodata-stays-unpublicized-for-1-0.md)).
- Nothing is published, tagged or deployed without Ian's go. Private main publishes nothing.
- No check, limit or allow list is loosened to pass, and the release has no allow-list entries.

## Where things stand, 2026-12-09

Main 229d86bac passed the full run (landing gate and nightly live check; the same-question sweep had 0 of 394 groups failing). Ian then asked for a whole-project assessment before release. Its records: [architecture and BioData audit](records/2026-12-09-architecture-and-biodata-audit.md), [docs review](records/2026-12-09-docs-review-release-candidate.md), [spot check with a third model](records/2026-12-09-terra-spot-check.md) and the hosting audit in the hosting repository. Old branches and worktrees of landed tickets were removed the same day.

What it found:

- Layering, CLI and MCP parity, and generated JSON with schemas are in good shape and enforced by tests.
- BioData is not finished: 237 content types are still declared in core (222 in `biomcp-types`, 15 in the adapters), and three finished tickets (1393, 1394, 1396) say more than landed.
- The docs branch had not merged the name-rule work and disagrees with main in about a dozen pages; release notes on main are stale in five places.
- Six spot-check cases all graded A or A−, with no wrong fact, and five reply faults that cost agents calls.
- The live hosted service still runs the 2026-11-16 build.

## Order

1. Now, in parallel: combination names without commas (1433); the docs line lands on main with every docs-review fix (1432); label-history refusals and limits (1434); `fields` inside the MCP action object (1435); then drug search under parallel load (1436, after 1433).
2. The BioData move, as [planned](planning/biodata-move.md): wave 0 (a guard test that fails when a content type is added to core; BioData carries its published schemas; one document per `biodata.*` schema ID), then seven family pairs in wave 1 and seven in wave 2, then closing (the guard's pending lists are empty and removed, tickets 1393, 1394 and 1396 are true, BioData's move list is closed and versioned, the schema baseline is reset to the main commit the tag is cut from, and the tag must hold exactly those schemas). Core main re-pins BioData once per wave, by the lander.
2a. BioData stays unpublicized for 1.0 (Ian, 2026-12-14; [decision](decisions/2026-12-14-biodata-stays-unpublicized-for-1-0.md)): BioMCP 1.0 ships with BioData pinned at an exact Git commit behind the scenes and does not wait for a public BioData 1.0 tag. Public website pages, release notes, roadmap, and public schema/field descriptions stop advertising BioData as a standalone product; a schema change still re-cuts the 1.0.0 baseline (`make schema-baseline-recut`). This supersedes the 2026-12-13 wait (Jarvis question 2067).
3. Each ticket that changes a reply updates its docs pages and saved replies in the same change; site examples are re-recorded once after the last wave.
4. Qualification on the final commit: the full suite, the nightly live check, one stress run and the full rehearsal. The PM then tells Ian it is ready and stops.
5. Hosting re-pins to that commit and the final docs commit (hosting 0058) and prepares both images.
6. The persona run, when Ian says: "Another run of personas will be done by us when I say. And then we will look at accuracy and efficiency. And evaluate agents and CLI" (2026-12-20, via Jarvis question 16036). It is prepared beforehand, and no model runs on it before he starts it. He, Jarvis and the PM read the results together.
7. Ian's go (2026-12-10, via Jarvis question 862): "happy to publish it once everything's passing and it goes through another adversarial review." So once final qualification passes, a fresh reviewer runs `skills/adversarial-project-review`, blockers are fixed, then, in one release session: deploy hosting from the approved candidate, check that biomcp.org serves the 1.0 installer (`release/check_installer.py`, which the tag workflow requires), join the public history and tag (0294), publish the site. The 2026-12-12 adversarial review (finding R1) found the earlier order, tag before deploy, could not publish.

## How work lands

- Developers and reviewers follow `repos/agents/skills/team.md` on Relay. A developer runs about three jobs per ticket (`repos/agents/skills/developer.md`): the targeted test red, then green with every focused target in one combined job, then `relay ticket check` once on the final pushed tip; more only for a question it names. A fresh reviewer reads the developer's job logs, runs at most one job for a question it names in the verdict, and accepts or rejects; `relay ticket land` runs `make landing-gate` on the squashed candidate. Nothing lands on a narrower check: on 2026-12-04 hand-landed batches gated with handoff-check let a broken client check reach main.
- When a ticket changes the shared Rust case runner, run `cargo clippy --locked -p biomcp --test cases --test tools -- -D warnings` first in its focused check.
- Use the answer, command and reply to find the cause before filing a fix, and put a confirmed gap in the owning tool, reply or guidance. Rewrite a question that asks for something the source does not return ([source fidelity decision](decisions/2026-12-01-review-answers-against-source-apis.md)).
- The long stress suite runs once at final qualification, not at every landing.

## Efficiency

- Cost: 20 million tokens per landed ticket from December 19, 5 PM to December 20, 8 AM (119 million for six). The dearest was the drug-name redesign, 1608, at 50 million. It is paused until after 1.0.
- Biggest waste: queued jobs that fail late on structure, lint or stale generated files, and developers waiting for them.
- What we do: every fix loop uses `quick`; one full check per batch; `make handoff-check` shows every quick failure in one run.
- Fast check: `quick make handoff-check`.
- Not cut: a live read for a live-source fix, a fresh review of risky code, and the full check before landing.

## Waiting on Ian

Questions for Ian go through Jarvis, who asks him in chat (Ian, 2026-12-20).

Only Ian can do these before the release:

- Start the persona run, once the release checks have passed, and look at its results.
- Give the final go after that.
- Check both PyPI projects ([steps](../release/pypi.md)). Only an owner can allow the 1.0 workflow to upload.
- Read the new PyPI page for [biomcp-cli](../release/biomcp-cli.md). He approved the one for [biomcp-python](../release/biomcp-python.md) on 2026-12-20.

Decided on 2026-12-20:

- 1.0 ships when it is done: "Software when done. Don't track pr." No press release is planned for here.
- "Take out fhir": nothing public in 1.0 mentions it, and it is promised for no version.
- Drug names ship as they are. The redesign (1608) waits until after 1.0 and starts with its answers and design.
- `biomcp-python` becomes a way to install the new BioMCP. A Python library (1614) is a longer-term goal.

Hosted stays restricted for 1.0 (Ian, 2026-12-10, question 879: "That's fine. Let's keep it in restricted mode.")

Ian answered the publish decisions on 2026-12-10 (Jarvis question 866): the LICENSE names the company (ticket 1466); the hosted legal pages follow GenomOncology's website terms and privacy policy, which the privacy officer and CFO reviewed (hosting 0165); the sign-in provider's test clients are cleaned up just before the deploy; Ian signs in to AWS when the release is tagged (now proposed: at the start of the release session, since the deploy precedes the tag; asked through Jarvis); internal names in public history stay; the old local `biomcp` folder is archived after 1.0.

- BioMCP's own policies v1.2 (2025-06-18) are the hosted legal text: Ian approved on 2026-12-11 (Jarvis question 1258); hosting 0167 landed.


## Publication

Prepare one local merge with current public main as first parent and the approved final candidate as second, preserving old history and tags. After explicit approval, push only the `v1.0.0` tag on that merge. Its workflow qualifies, publishes, checks public-channel installs and promotes. Fast-forward public main only after success; failure leaves public main untouched. Ticket 0294 owns this sequence. There is no promised release date.

## After 1.0

- Drug names: replace the live guessing across sources with a local drug-name table, judged by the 1,058 recorded answers (tickets 1608 and 1616).

Ian's direction of 2026-10-29 (relayed in m14819): BioMCP becomes the data and control plane for precision-medicine context for agents. It reaches FHIR servers and OMOP databases through adapters that turn their replies into BioData values, with no ORM and no hand-written API client. FHIR search and FHIRPath become BioMCP getters, and OHDSI's queries become BioMCP commands. None of this changes 1.0, and it is promised for no version (Ian, 2026-12-20: "Take out fhir").

- For clinical records only (FHIR and OMOP), BioData types only the small values: time with precision, decimal, unit, quantity, coded value, identifier, record key, source and loss (BioData's ruling of 2026-10-30, m15631). Record shapes, FHIR and OMOP adapters, SQL on FHIR views and query logic live in BioMCP, because FHIR R4 to R6 and OMOP 5.3 to 5.4 all stay live.
- FHIR commands: search and get patient with sections, search observation, condition, medication and encounter, get report, each planned from the server's capability statement with fixed fallbacks and echoed requests, and a sync command that fills an offline store through bulk export.
- OMOP commands: concept search and hierarchy, concept set resolution, person search and profile, Phenotype Library cohorts, counts and attrition, characteristics, incidence, and database summary and quality, running OHDSI's declarative artifacts (Circe, SqlRender, QueryLibrary, Achilles, DataQualityDashboard) natively in Rust, with OHDSI tools only as reference answers in tests.
- Open questions for planning: cohort counts break get study's promise to calculate no frequencies; real databases need a minimum cell count (OHDSI's default is 5); and whether linking a FHIR library counts as running another tool.
- BioData's experiments 507 and 508 tested shared clinical records and found that they failed across backends; planning starts from 508's record findings (encounter kind, observation stay, microbiology shape, medication kind).
- Licensed data stays private: GENIE, UMLS, TCGA, JAX-CKB and all other licensed material live only in private repositories, private experiments or our machines, and public ISCN tests share nothing with the ISCN book's examples.

## After 1.0

BioMCP 1.0.0 was published on December 21, 2026. The 1.0.1 bugs are the tickets marked `Milestone: 1.0.1`; ticket 1608 on drug names was paused until now.

**Must never happen:** a push of a tag, a publication or a deploy without Ian's word; a package version reused; a BioMCP notice that says more than its source does; a source's failure shown as "nothing found".

**Known gaps, not yet tickets:**
- One MCP server process grew to 512 MB over three rounds of 40 calls, most of it on the metformin label call, and doesn't hand memory back. It needs a long soak run in 1.0.1.
- No AI app has been tried with the live 1.0 service.
- In a November test an app had to sign in again when its login expired, because the sign-in provider sent no renewal token.
- `drug/label-currency-history` failed once on a busy machine, probably on the PDF read's time limit. Make it hold under load.

**Questions for the next plan:**
- MCP took 31 calls a question where the command line took 10, on six old questions on December 20. Could one call name a tool and run it?
- Agents in code mode look for tools named `article` or `trial`, find only `search_tools` and `call_tool`, and go to the web. Should code mode see each tool by name?
- What counts as the same drug across brands, salts, combinations and countries, decided once for every source?
- Sixteen new questions nobody has run would show how 1.0 does on questions that didn't shape it.
