# 1450 — Name fallback never searches a bare salt word

Status: COMPLETE.
Landed: 7a634df75a0eaf6a5024e74bc3eb078325c6347e

## Outcome

A search that expands a drug name into other names never sends a name the search source will read as a different, broader thing. `search article Exkivity` returns the same articles (about 130) whether name expansion finishes or falls back to ChEMBL's names, and never runs a query on a bare salt or ion word such as "succinate".

## Why

Review of ticket 1436 (job m5:160): under parallel load, article search for Exkivity fell back to ChEMBL's names; one of them, "AP-32788 SUCCINATE", was read by PubMed as "succinate" and the reply returned 68,540 articles instead of 130, marked complete. A reply complete for the wrong thing is a bug (Ian, 2026-12-08), and the same question must get the same answer. Separately, a Drugs@FDA search for Pepaxto fails at 20 seconds every time, on main too (m5:168).

## Starts from

- Starts from: the name fallback path in the drug name resolver (`crates/biomcp-query/src/drug/resolve/`) and how each search command (article, trial, adverse event, label, Drugs@FDA) turns resolved names into source queries; how PubMed parses a name with a code and a salt word (quote it as a phrase, or drop the salt form, whichever matches what the source documents); the 1436 findings in `sdlc/tickets/1436-*.md`. Reproduce both through a job first: Exkivity article search with name expansion forced to fall back, and Pepaxto on Drugs@FDA.

## Keeps

- Keeps: every name-lookup deadline and source pace; replies for names whose expansion finishes today; the one-row-per-source shape.

## Proof

- Proof: a saved-reply case where the fallback names include a code-plus-salt name and the article query stays on the drug (fails on main); a sweep of the 71-brand table's ChEMBL fallback names through each search command's query builder showing none reduces to a salt, ion or common word; the Drugs@FDA Pepaxto cause found and fixed or reported plainly in the reply; the fast check; the docs check.

## Findings (2026-12-10)

### Reproduction on main (relay job m5:236, 1636d7937, release build)

- `search article Exkivity` alone: `complete`, 130 articles, names from MyChem record AZSRSNUQCUDCGG-UHFFFAOYSA-N (mobocertinib).
- The fallback: when the record read does not finish, MyChem's phrase read for Exkivity names two structures (mobocertinib and its succinate), so the lookup falls to ChEMBL's copy in MyChem, which states only the succinate record CHEMBL4802239: MOBOCERTINIB SUCCINATE, AP-32788 SUCCINATE, AP32788 SUCCINATE, TAK-788 SUCCINATE, Exkivity. None is mobocertinib itself.
- PubMed's guide says a quoted phrase missing from its phrase index loses its quotes and goes through automatic term mapping. ESearch shows `"AP-32788 SUCCINATE"` translated to the succinate MeSH and text terms, 68,535 articles, with `quotedphrasesnotfound` naming the phrase. The same phrase tagged `"AP-32788 SUCCINATE"[All Fields]` stays a phrase and matches nothing; a tagged phrase PubMed holds matches what the untagged one did (imatinib mesylate 13,598, AMG 510 74, ARRY-142886 116, melphalan flufenamide 47).
- Europe PMC, PubTator and ClinicalTrials.gov keep a quoted phrase whole (0 for "AP-32788 SUCCINATE"); openFDA phrases are exact or phrase matches. LitSense ranks sentences by meaning and returned 100 sentences for AP-32788 SUCCINATE against 38 for AP-32788, the rest about succinate; Semantic Scholar takes plain text the same way.

### Change

- PubMed: each resolver name in the Boolean group is sent `"NAME"[All Fields]` (`name_fit::pubmed_alternatives`).
- Semantic Scholar and LitSense (one request per name): a stated salt form is sent as its molecule, once (`name_fit::ranked_terms`); the typed name stays as typed. Their "searched N of M names" notice counts those terms.
- A fallback whose names come from a salt's own record also searches each of that record's names in the same salt with the salt word removed (`name_gather::with_molecule_names`), so Exkivity's fallback searches mobocertinib, AP-32788, AP32788 and TAK-788 as the finished lookup does. Only the record's own salt, read from its first preferred name, is stripped; a record that is not a salt form adds nothing; a mineral salt is never cut to its ion. Finished lookups are unchanged. Article and trial searches take these names from the lookup (`search_names::Molecules::Added`); label, Drugs@FDA, recall, FAERS, EMA and DSC searches already add a salt form's molecule and look it up themselves (1405, `name_gather::gather`), and PGx searches each salt form's molecule, so their lookups are unchanged. `gather` no longer looks up a short code such as J1 as a molecule.

### Sweep

- Fixture `crates/biomcp-query/src/drug/search_names_tests/chembl-fallback-names.json`: the 103 ChEMBL molecules MyChem's copy states for the 73 brands of `sdlc/records/1420/1433-combination-probe.md` and for Exkivity, Pepaxto, Truseltiq, Aliqopa, Ukoniq and Gleevec. Every combination brand states several molecules, so its own fallback searches the typed name only; the sweep reads each molecule's names as if it were the one.
- Test `fallback_names_never_reduce_to_a_salt_or_ion_word` runs them through `with_molecule_names`, the name cap, and each builder: PubMed's group is only tagged phrases, the other Boolean group (Europe PMC, PubTator, ClinicalTrials.gov) only quoted phrases, every openFDA phrase quoted, no ranked term a salt form, and no added molecule name a salt or ion word.
- Live, PubMed ESearch for each of the fixture's 1,159 names of more than one word, untagged and tagged (2026-12-10): 282 PubMed holds as phrases and both forms match the same count; 291 match nothing either way; 586 matched only because PubMed searched some of their words, 45 of them over 10,000 articles ("Children's advil-flavored" as children, 3.7 million; "Levomefolinate calcium" as calcium, 725,351; "Arthrofen 200" as 200; "Ranvera mr" and "Bolamyn sr" as journal abbreviations; AP-32788 SUCCINATE as succinate). Tagged, those 586 match nothing, and no tagged name matched more than its untagged form.

### Drugs@FDA and Pepaxto

- Cause, ours (job m5:236's request log): openFDA answers each Drugs@FDA request for Pepaxto in under a second with 404, no application. The empty answer then starts the alias retry (`drug/aliases/search.rs`): BioMCP searches Drugs@FDA again under each name another source states (Melflufen, melphalan flufenamide and more), and each retry widens its own name again through MyChem at one read a second. The retries ran until the 20-second command time was spent, and the last one, started with no time left, failed and was returned as the reply in place of the answered search: `failed`, Drugs@FDA `deadline-exceeded`.
- Change: a retry the selected source does not answer is never returned in place of the search's own answer; the selected source keeps its answered row, and a notice on it says the search for the typed name returned no rows and the searches under the other names did not finish, naming them, with the search `partial` at that notice. No deadline or pace changed.
- After the change (relay job m5:254): `search drug Pepaxto --source drugsfda` replies `partial` in 20.1 s with Drugs@FDA `ok`, total 0, the name-lookup notice, and "The search for \"Pepaxto\" returned no rows, and searching the names other sources state for it did not finish. drugsfda did not answer for CK 1535." Drugs@FDA holds no Pepaxto application under any of its names; the retries still spend the command's time, because each widens its name through MyChem's paced reads again (the read count is ticket 1442's).

### Saved-reply proof

- Case `article/search/salt-name-fallback` replays `search article Pepaxto` recorded live on the branch (relay job m5:263). Pepaxto's lookup runs out of time alone, as 1436 found, so it falls back to ChEMBL's salt record CHEMBL4297403 without any forced setting. Exkivity could not serve: alone its lookup finishes, and a shorter `drug_name_lookup_seconds` (1 to 4, jobs m5:236 and m5:254) either finishes or leaves no time for ChEMBL's read, so the typed name alone is searched.
- Main, live, twice (m5:263): `partial`, 122 articles; PubMed searched "CK 1535" as ck and 1535, "J-1 HYDROCHLORIDE" as j 1 and hydrochloride, "J1 hydrochloride" as j1 and hydrochloride. Branch, live, twice: `partial`, 86 articles, every name a tagged phrase, MELPHALAN FLUFENAMIDE added. Main sends the untagged term, which the replay does not hold, so the case fails on main.
- Case `same-question/article-drug-syntax` re-recorded whole (m5:254): hydrocortisone and Cortef now find 5,985 articles, not 6,098. Four of the 32 names are not in PubMed's phrase index; untagged, PubMed mapped U-cort to the hydrocortisone MeSH heading and added 114 articles holding none of the names. This is the one finished-lookup reply the change moves, and it moves because a name is now searched as written.
- The synthetic `search/drug-names` PubMed replies were renamed to the tagged request; their bodies are unchanged.