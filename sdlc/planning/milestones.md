# Milestones

Each milestone says what it delivers, what it serves and how we know it is done. `sdlc/plan.md` orders the current milestone's stages. Every entity milestone runs its slices as `planning/slices.md` says, and each slice files its own tickets.

The 1.0 bar is parity with BioMCP 0.9's search and get: every useful behavior a clinician or agent relies on in 0.9 search and get works in 1.0, proved by the same harvested cases run against both binaries and compared by the facts they assert.

## 1. Foundations, genes and articles

Delivers: the workspace and crate layout, the lint ratchets, the shared transport with record and replay, the biodata conventions and schema generation, the outside-in runner, the JSON envelope and schema contract, the one MCP tool, then the gene slice and the article slice.

Serves: one typed, layered base that every later entity reuses, proved end to end by the simplest entity and by the entity where 0.9 fails a clinician most visibly.

Done when: `make landing-gate` passes with every ratchet at its 1.0 target. Every gene and article command and option has a harvested case that passes through the CLI and the MCP tool. Article search keeps every plain PubMed relevance hit or reports a partial source, AKT1 E17K's two key papers rank on page one, two full walks agree, and a warm page makes no request. The article adapters' sizes are measured against the estimate in `architecture.md`.

## 2. Variants and trials

Delivers: the variant slice and the trial slice. The variant slice settles where variant parsing lives. The trial slice builds the drill-downs that set the progressive disclosure pattern: a search returns trial headers, and subcommands drill into locations, outcomes, eligibility and other sections.

Serves: the questions that tie a patient's variant to evidence and to open trials.

Done when: every variant and trial command and option has a harvested case, trial counts match ClinicalTrials.gov's count for the same filter, and every 0.9 variant and trial command and option is ported, renamed or dropped by a named ruling.

## 3. Drugs, diseases and their bundles

Delivers: the drug, disease and adverse event slices, with the local data bundles each design keeps, such as EMA and WHO data, as local sources.

Serves: approval, label, safety and disease identity questions.

Done when: every command and option in these entities has a harvested case, each bundle the designs keep syncs and answers through the adapter shape, and a clinical reviewer has confirmed every changed drug identity answer.

## 4. The remaining entities

Delivers: the protein, pathway, phenotype, pharmacogenomics, GWAS, diagnostic, cell line, author and study slices. Study get returns the study and its files. Analysis and charts stay out.

Serves: the long tail of search and get that agents use around the main entities.

Done when: every command and option in these entities has a harvested case, and every 0.9 search and get command and option is ported, renamed or dropped by a named ruling.

## 5. Parity and history

Delivers: the parity run over both binaries, generated reference docs, a short hand-written guide, the recipes drawn from harvested cases, the release pipeline reused from 0.9, a release gate that compares schemas with the last released copy, and the history replacement.

Serves: users move from 0.9 to 1.0 without losing an answer they rely on.

Done when: the parity run shows every asserted fact that 0.9 gets right is also right in 1.0, every documented command runs against recordings with a zero exit, and Ian approves the release. The last step replaces the BioMCP repository's history with this repository's history, keeping its stars and release history.

## 6. Post-1.0 correctness follow-ups

Delivers: narrow-reader cache preservation, truthful offline diagnostics for expired negative knowledge, and actionable guidance when ClinicalTrials.gov rejects a continuation request.

Serves: the November 9 cache review and the corrected trial-cursor report supplied on November 10, which describes rejected-continuation guidance as nonblocking. These follow-ups do not hold the 1.0 cut.

Done when: a narrow reader cannot delete a valid cached answer usable by a wider reader; offline replies distinguish expired absence knowledge from no cached answer without treating stale absence as current fact; and a rejected trial continuation identifies the request and offers an explicit fresh first-page restart that preserves filters. The remaining continuation diagnostic is implemented after 1.0 publication without guessing a registry cursor lifetime.

## 7. Efficient and effective agent tooling (1.0)

Delivers: an agent reaches a right answer through BioMCP with fewer tokens and fewer failed calls than through curl. The known costs at the start: MCP replies carry the same JSON twice by default; the typed tool list costs about 19,400 tokens; no command returns chosen fields only; a next-page step arrives as command-line words rather than a call a chat client can make; and concurrent calls are refused with a capacity error. It also delivers the two front doors Ian named, one for chat clients and one for coding agents, each with a short generated map of commands.

Serves: the 2026-11-11 decision, and the paper's claim.

Done when: its open tickets have landed. The earlier bar, at least 20% fewer total tokens than plain curl on the baseline questions, no longer gates 1.0 (`decisions/2026-11-11-stop-the-token-race-with-curl.md`); the Amazon Quick-shaped bench round (bench 0035) reports where BioMCP stands for chat clients.

Ordered by the 1.0 baseline (`biomed-agent-bench/results/baseline-1.0.md`) and the 2026-11-11 decision that this is 1.0 work. Amazon Quick's launch in late November sets the date for the typed-tool fixes.

## 8. Gaps where curl won (1.0)

Delivers: the answers the persona runs got from curl or web search and not from BioMCP: trial enrollment and why-stopped, gene-set enrichment, approvals by company, participant flow, per-paper open-access rights, Orphanet prevalence, the WHO essential medicines list, OpenAlex institutions, and name expansion with disclosure on every filter that takes a name.

Serves: Ian's goal of sources and capabilities that make the personas happy. It is 1.0 work under the 2026-11-11 decision that agent tooling goes in 1.0, so its tickets land on main. Evidence: `biomed-agent-bench/personas/rollup.md`. That suite was run and graded by one agent, so each item is reproduced on current main before its ticket is filed.

Done when: each listed question is answered by one BioMCP command, and a different model regrades the eleven suites from their logs.

## 9. Saved work (1.1)

Delivers: saved collections, saved queries, result snapshots and "what changed since last time", through the same commands locally and hosted. Locally they live in the SQLite store; hosted, in the account's storage. Records hold typed references, queries and as-of dates, never copies of source content.

Serves: Ian's goal of state for the MCP "both locally and on the cloud", and hosting's "beta with saved work" milestone. Its code is built on the `1.1` branch, not main, until the PM merges that branch.

Unknown: the rule for reading a saved record after its schema's major version changes, since today's rule is an exact pin with no compatibility promise. Decide that rule, with one design review, before the first ticket. Documents, cases, lab reports and variant files come after this milestone shows people use it.

Done when: an agent saves a collection and a query in one session, a later session lists what changed, the same commands work against the hosted account, and the user exports everything as typed JSON.

## 10. Source reach

Delivers: every record class a source holds is reachable through a BioMCP route, or is marked unsupported in that source's help; a reply never reads "complete" when BioMCP could not look; and fixed choices (dataset, build, drug role, default filters) are stated in the reply and can be changed.

Serves: the CIViC benchmark pilot (biomcp-eval record of 2026-11-27) and the source reach census (`records/2026-11-27-source-reach-census.md`), which found record classes with no route in most sources.

Done when: tickets 1204 to 1241 have landed or been ruled out by name; the standing offline reach check runs in the landing gate; and the weekly live census reports reach at or above its recorded floor for each source.

## Later, unordered

Each waits for a consumer or for Ian. None has tickets.

- The browsable wiki over the store, served at `/` by `biomcp serve --http`.
- A Postgres store, once a shared deployment needs concurrent writers.
- Study analysis and charts.
- Python and TypeScript bindings for `biodata`.
- A merge of `biodata` with another biodata crate into one open-source crate.
- Bounded reading of PDF supplements and appendices, which experiment 497 showed hold variant evidence that BioMCP can only link today. Its 2026-10-27 rerun confirmed the gap remains.
- A sourced lookup from a gene and protein change to its rsID, so an empty LitVar protein lookup such as CDH1 D882N can reach the rsID's papers. Experiment 495's 2026-10-27 recheck raised it; 0335's recovery steps cover 1.0.
- A `schema validate` command that checks a JSON document against a published schema, and a field-path listing per schema for `jq` users. Experiment 501 raised both on 2026-10-28, following Ian's direction that the CLI tells an agent what JSON it will emit, shows any schema and validates a document against one.
- A standing agent evaluation run on each release: fuzzy multi-entity tasks modeled on MCP-Bench and InfoMosaic-Bench, scored on the same judged dimensions with paid model calls after Ian approves their cost, so regressions in agent results show before publication.
- FHIR patient reading and OMOP adapters, promised for no version (Ian, 2026-12-20: "Take out fhir"). No released 0.9 version reads FHIR: v0.9.3 has no patient entity, and the FHIR work exists only on the earlier unreleased 1.0 line's branch. It is not a 1.0 regression, and nothing public in 1.0 mentions it.
