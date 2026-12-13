# Plan: finish BioMCP 1.0

Ticket state lives in Relay; tickets filed before 2026-12-09 and parked for publication (0294, 0401) finish on pm. This plan gives the promises and the order. Earlier versions of this file are in Git.

## Promises

- BioMCP proxies public sources and makes no clinical decisions. A reply that is complete for the wrong thing is a bug (Ian, 2026-12-08).
- The same question gets the same answer (ticket 1405).
- 1.0 is done when the tools are efficient and every persona reaches A− or better ([decision](decisions/2026-11-12-1-0-is-done-when-tools-are-efficient-and-personas-reach-a-minus.md)), and BioMCP builds on BioData ([decision](decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md), [how it finishes](decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).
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
2a. BioData 1.0 comes first (Ian, 2026-12-13, via Jarvis question 2067): "my goal is to not release BioMCP and BioData until I have at least some confidence that we've thought through as much as we know today, and have adjusted BioData to support the long-term goals of" the projects that rely on it, "and then making any necessary updates to BioMCP as well." Order: a cross-project adversarial review of BioData; BioData adjusted for those long-term goals; every project that relies on BioData approves BioData 1.0; BioMCP updates to it; then steps 4 to 6. BioMCP 1.0 does not ship on a BioData dev commit. Until then BioMCP work that does not depend on BioData's final shape continues, and a schema change re-cuts the 1.0.0 baseline (`make schema-baseline-recut`).
3. Each ticket that changes a reply updates its docs pages and saved replies in the same change; site examples are re-recorded once after the last wave.
4. Qualification on the final commit: the full suite, the nightly live check, one stress run, and one spot check of six persona cases.
5. Hosting re-pins to that commit and the final docs commit (hosting 0058) and prepares both images.
6. Ian's go (2026-12-10, via Jarvis question 862): "happy to publish it once everything's passing and it goes through another adversarial review." So once final qualification passes, a fresh reviewer runs `skills/adversarial-project-review`, blockers are fixed, then, in one release session: deploy hosting from the approved candidate, check that biomcp.org serves the 1.0 installer (`release/check_installer.py`, which the tag workflow requires), join the public history and tag (0294), publish the site. The 2026-12-12 adversarial review (finding R1) found the earlier order, tag before deploy, could not publish.

## How work lands

- Developers and reviewers follow `repos/agents/skills/team.md` on Relay. A developer runs about three jobs per ticket (`repos/agents/skills/developer.md`): the targeted test red, then green with every focused target in one combined job, then `relay ticket check` once on the final pushed tip; more only for a question it names. A fresh reviewer reads the developer's job logs, runs at most one job for a question it names in the verdict, and accepts or rejects; `relay ticket land` runs `make landing-gate` on the squashed candidate. Nothing lands on a narrower check: on 2026-12-04 hand-landed batches gated with handoff-check let a broken client check reach main.
- When a ticket changes the shared Rust case runner, run `cargo clippy --locked -p biomcp --test cases --test tools -- -D warnings` first in its focused check.
- Use the answer, command and reply to find the cause before filing a fix, and put a confirmed gap in the owning tool, reply or guidance. Rewrite a question that asks for something the source does not return ([source fidelity decision](decisions/2026-12-01-review-answers-against-source-apis.md)).
- The long stress suite runs once at final qualification, not at every landing.

## Waiting on Ian

Hosted stays restricted for 1.0 (Ian, 2026-12-10, question 879: "That's fine. Let's keep it in restricted mode.")

Ian answered the publish decisions on 2026-12-10 (Jarvis question 866): the LICENSE names the company (ticket 1466); the hosted legal pages follow GenomOncology's website terms and privacy policy, which the privacy officer and CFO reviewed (hosting 0165); the sign-in provider's test clients are cleaned up just before the deploy; Ian signs in to AWS when the release is tagged (now proposed: at the start of the release session, since the deploy precedes the tag; asked through Jarvis); internal names in public history stay; the old local `biomcp` folder is archived after 1.0.

- BioMCP's own policies v1.2 (2025-06-18) are the hosted legal text: Ian approved on 2026-12-11 (Jarvis question 1258); hosting 0167 landed.


## Publication

Prepare one local merge with current public main as first parent and the approved final candidate as second, preserving old history and tags. After explicit approval, push only the `v1.0.0` tag on that merge. Its workflow qualifies, publishes, checks public-channel installs and promotes. Fast-forward public main only after success; failure leaves public main untouched. Ticket 0294 owns this sequence. There is no promised release date.

## After 1.0

Ian's direction of 2026-10-29 (relayed in m14819): BioMCP becomes the data and control plane for precision-medicine context for agents. It reaches FHIR servers and OMOP databases through adapters that turn their replies into BioData values, with no ORM and no hand-written API client. FHIR search and FHIRPath become BioMCP getters, and OHDSI's queries become BioMCP commands. None of this changes 1.0.

- For clinical records only (FHIR and OMOP), BioData types only the small values: time with precision, decimal, unit, quantity, coded value, identifier, record key, source and loss (BioData's ruling of 2026-10-30, m15631). Record shapes, FHIR and OMOP adapters, SQL on FHIR views and query logic live in BioMCP, because FHIR R4 to R6 and OMOP 5.3 to 5.4 all stay live.
- FHIR commands: search and get patient with sections, search observation, condition, medication and encounter, get report, each planned from the server's capability statement with fixed fallbacks and echoed requests, and a sync command that fills an offline store through bulk export.
- OMOP commands: concept search and hierarchy, concept set resolution, person search and profile, Phenotype Library cohorts, counts and attrition, characteristics, incidence, and database summary and quality, running OHDSI's declarative artifacts (Circe, SqlRender, QueryLibrary, Achilles, DataQualityDashboard) natively in Rust, with OHDSI tools only as reference answers in tests.
- Open questions for planning: cohort counts break get study's promise to calculate no frequencies; real databases need a minimum cell count (OHDSI's default is 5); and whether linking a FHIR library counts as running another tool.
- BioData's experiments 507 and 508 tested shared clinical records and found that they failed across backends; planning starts from 508's record findings (encounter kind, observation stay, microbiology shape, medication kind).
- Licensed data stays private: GENIE, UMLS, TCGA, JAX-CKB and all other licensed material live only in private repositories, private experiments or our machines, and public ISCN tests share nothing with the ISCN book's examples.
