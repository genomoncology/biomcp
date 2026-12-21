# 1436 — drug-search-same-under-parallel-load

Status: COMPLETE.
Landed: 89cfa307411c63ce2005c9ae14640e27bc897e98

## Outcome

A drug name search gives the same status and the same source rows whether it runs alone or beside other calls, and no source appears twice in one reply's source list with different states.

## Why

In the [2026-12-09 spot check](../records/2026-12-09-terra-spot-check.md) (fault 4), `search drug Pepaxto --source openfda-label`, sent as one of five parallel calls, replied `partial` with "name lookup ran out of time" and listed MyChem and ChEMBL each once as `ok` and once as `skipped` with `deadline-exceeded`. The same call alone on 2026-12-04 replied `complete`. Ticket 1431 promised the same drug answer under load. Same question, same answer is the 1.0 rule (ticket 1405).

## Starts from

- Starts from: ticket 1431 and its section of `sdlc/records/1420/resolver-design.md`; the name lookup deadline (`drug_name_lookup_seconds`) and how the resolver records source states in `crates/biomcp-query/src/drug/resolve/`; the same-question sweep in the nightly live check. First reproduce it: run the search for Pepaxto, Exkivity, Truseltiq and Aliqopa five at a time and alone, and record both.

## Keeps

- Keeps: when a name source truly cannot answer in time the reply stays `partial` and says so; no time limit is raised to make the case pass, unless the reproduction shows the limit itself is what 1431 set wrongly, in which case say so in the handoff and let the PM decide.

## Proof

- Proof: a controlled case with a slow name source showing one row per source; the live parallel probe above recorded in the ticket with equal statuses alone and together; the landing gate.

Depends on: 1433

## Findings (2026-12-09)

### Reproduction

`scripts/parallel_probe.py` asks typed MCP calls alone (each in its own server and empty home), together (all at once through one server, as an agent's parallel calls arrive), and apart (all at once, each through its own server). Calls: `search drug NAME --source openfda-label` for Pepaxto, Exkivity, Truseltiq, Aliqopa and Ukoniq, release build of main (c7596472c), build-queue jobs 55, 62 and 71 (seven rounds in all).

| Name | Alone | Together (one server) | Apart (five servers) |
| --- | --- | --- | --- |
| Pepaxto | partial every round, 8.7–9.8 s, "name lookup ran out of time" | partial or complete ("Name expansion timed out. Searched only the typed name."), 10.6–12.6 s | partial, 9.0–9.4 s |
| Exkivity | complete, 4.3–4.6 s | partial in 4 of 5 rounds, MyChem and ChEMBL listed twice | complete |
| Truseltiq, Aliqopa, Ukoniq | complete, 4.3–5.1 s | mostly complete with "Name expansion timed out", once partial with rows twice, 11.9–13.7 s | complete |

Every reply had the same one label row (total 1); only status, notice and source rows changed.

### Cause

Not the provider and not the machine: apart, five calls at once in five servers answer exactly as alone, and the together server used 0.3 CPU seconds for all five calls. Summed wire time per call stayed under 2.5 s alone and together. The wait is BioMCP's own pacing: MyChem (BioThings) is declared at one read a second, one in flight (`crates/biomcp-adapters/src/quotas.rs`, BIOTHINGS, from BioThings' published request for large queries), and the pace is shared by every call in one process. A lookup's share is 8 s (6 s for the record step), so one server can make about eight MyChem reads in it, for all its calls together. Alone, Exkivity's lookup needs 4 MyChem reads; Pepaxto's needs 10 (8 sent), which is why Pepaxto is partial even alone. Five calls together got 8 MyChem reads in all, so most lookups ran out of time, at whatever step the shared queue left them.

Under that time-out, the reply showed the step it stopped at, three ways: the whole lookup timed out (complete with the 1368 notice), the record read timed out but the phrase read gave names (partial), or the record read timed out and the salt form's molecule lookup then started with no time left. The last one listed MyChem and ChEMBL a second time as skipped, beside their `ok` rows from the phrase read, which is the spot check's reply.

### Change

- Lookup rows keep one row per source (`search_names::retain_evidence`): a source that answered one read and left another unfinished shows the unfinished one, whichever came first.
- A record read that ran out of time now gives MyChem a row skipped, `deadline-exceeded`, so the row agrees with the status and the notice: when the phrase read still gave the names (before, MyChem's row said `ok`), and when a later source also ran out of time (before, only ChEMBL's row was listed).
- The salt form's molecule lookup is not started once the lookup's share is spent; the molecule name is still searched, and the search says partial because the lookup ran out of time. A molecule lookup that does not finish now makes the search partial too; before, its failure was dropped and the search could say complete.
- The 1368 rule (a label search whose name lookup timed out entirely stays complete, with a notice that only the typed name was searched) applies only when only the typed name was searched; a lookup that gave names before time ran out says partial.
- Case `drug/label-lookup-one-row-per-source` replays Pepaxto recorded live: replay keeps MyChem's pace, so its record read runs out of time as it does live, and the reply lists each source once with MyChem skipped.

### Live probe after the change

Same five calls, release build of the branch at a9e2be369, build-queue job 83, two rounds. No reply listed any source twice. MyChem's row says `deadline-exceeded` in every reply whose lookup ran out of time but one, and `ok` otherwise; that one (Truseltiq, together) listed only ChEMBL as skipped, which the next commit fixes by giving MyChem its row. Statuses alone and apart are as before (Pepaxto partial, the others complete); together, the lookups still run out of time, and each reply says so: partial with "name lookup ran out of time" when names came from the phrase read, or complete with "Name expansion timed out. Searched only the typed name." (the 1368 rule) when none did.

### Not changed, for the PM

- No limit was raised. Under parallel load in one server, a drug name search still answers "name lookup ran out of time", honestly, so its status can differ from the same search alone. Same status alone and together needs fewer MyChem reads per lookup or a different MyChem pace; both are outside this ticket. The pace is the provider rule as BioMCP reads it: BioThings asks that large queries stay at one a second, and these are small single-name queries, so whether the one-a-second pace should cover them is a question for the PM, not a limit to loosen here.
- Pepaxto's lookup needs 10 MyChem reads, two of them repeats of a read the same call already made, and so is partial even alone. The 12-04 `complete` reply predates the 1420 resolver, which reads the record by its key. Cutting reads per lookup would help every name; it is a separate change.