# Terra spot check of the BioMCP 1.0 release candidate (2026-12-09)

## Verdict

Nothing found here blocks 1.0. Six persona cases ran once each on core `cc7514d4c8b404c95949ee89074c1eb0d3a14ea3` through the MCP chatbot arm with GPT-6.1 Terra answering. All six finished, well under the $1 cap, with every multiple-choice question right and 85 of 86 facts agreed right by both graders (the one split is an agent presentation slip, not a wrong fact). No BioMCP reply gave a wrong fact. The two faults from 2026-12-04 (label history changing with search phrasing; name search widening to short codes) did not recur. I found five small BioMCP usability faults, all "after 1.0", and two gaps in the eval runner now that GLM is gone.

## 2. Cases and why

All round 1, so the keys and the earlier results apply.

| Case | Persona | Why |
| --- | --- | --- |
| `pv-2` | Pharmacovigilance | Heaviest user of brand-name label reads and label history (tickets 1414, 1418, 1420, 1422, 1431); the case that failed on 12-04. |
| `ra-3` | Regulatory affairs | Fourteen brand names, four with no current label: tests name resolution, "absent" replies and the name-widening fix (1404, 1420, 1426). |
| `msl-3` | Medical science liaison | Label text search plus articles (1411 PubMed synonyms, 1423 PMC IDs). |
| `to-3` | Trial operations | Trial search and results; a control for "nothing else moved". |
| `tb-2b` | Tumor board | Combination regimen (inavolisib with palbociclib and fulvestrant), a brand with two reference products (Ibrance), and FDA companion-diagnostic lists (1420, 1428, diagnostics). |
| `pv-3b` | Pharmacovigilance | Three brand names through labels, approvals and label history in sections other than the boxed warning (1414, 1420). |

No case in either round touches the Genetic Testing Registry, so the GTR sync change (1429) is not tested here.

## 3. Results

Batch `terra-spot-check-cc7514d4`. Six agent runs, one each, no reruns (cap was 8). Call numbers below are 1-based lines of `record/calls-01-answer.jsonl`.

| Case | Facts right | Choices | Calls | Refused or failed calls | Seconds | Tokens | Catalog cost | Grade | Earlier grade |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `msl-3` | 6/6 | 5/5 | 13 | 0 | 59 | 212,217 | $0.051 | A | 12-04: Sol A (16 calls, 1 refusal), GLM A (14) |
| `pv-2` | 12/12 | 5/5 | 50 | 5 | 174 | 730,834 | $0.124 | A− | 12-04: Sol B+ (62 calls, 12 refusals) then A− (47, 1); GLM capped, F on 8107ccc3e |
| `pv-3b` | 12/12 | 5/5 | 21 | 2 | 97 | 354,970 | $0.065 | A | 12-03: Sol A (20, 2), GLM A− (29, 4); not run 12-04 |
| `ra-3` | 26/27 (one grader split on item 15) | 5/5 | 24 | 0 | 105 | 198,312 | $0.065 | A− | 12-04: Sol A− (36, 2), GLM A (32, 0) |
| `tb-2b` | 18/18 | 5/5 | 17 | 0 | 61 | 171,208 | $0.038 | A | 12-03: Sol A− (31, 4), GLM A− (36); not run 12-04 |
| `to-3` | 11/11 | 5/5 | 19 | 5 (rejected by the client schema check, never reached BioMCP) | 99 | 358,606 | $0.068 | A− | 12-04: Sol A (13, 0), GLM A− (23, 0) |

Notes on the grades:
- `ra-3` item 15 ("these 14 are all"): the answer lists exactly the 14 rows and adds none, but never states the count; one grader marked it stated, the other missed. Agent presentation, not a BioMCP fault.
- `pv-2`: the five refusals were one turn of five identical agent omissions (see fault 1). Every date is right, including Opzelura from first approval on 2021-09-21, the fact GLM got wrong on 12-04.
- `to-3`: the first big read (call 5, eight trials, 45 KB) was cut by the harness to about 20 KB before the model saw it, so the agent re-read five trials one at a time.

Fixed faults that stayed fixed:
- Label history by phrasing (ticket 1403): `pv-2` call 45, `drug {"action":"get","get":{"id":"NDA215309","source":"drugsfda","section":"label-history","label_section":"boxed_warning","find":"major adverse cardiovascular","every_version":true}}` returned `complete` in 4.5 s; the answer dates Opzelura's warning to first approval.
- Short-code widening (1404): `ra-3` calls 19–21 and 23 widened only to full names and long codes and returned one right label each.
- Generic-name approvals (12-03 fault): `ra-3` calls 16–18 found Exkivity, Truseltiq and Aliqopa applications by brand. Call 22 (`Pepaxto`, approvals) returned `absent`; I checked the saved FDA record `cases/round-1/cases/ra-3/sources/drugsfda-NDA214383.json`, which is FDA's own "No matches found", so `absent` is correct.
- PMA supplement restriction (12-03, `tb-2b`): calls 16–17 read `P170019` S062 and `P190032` S023 with no refusal.

## 4. BioMCP faults seen in the call records

None gave a wrong fact. All five are ranked AFTER 1.0.

### Fault 1. Label history with search text but no label section throws the history request away — AFTER 1.0

Call (`pv-2` calls 37–41, five brands): `drug {"action":"get","get":{"id":"Opzelura","source":"drugsfda","section":"label-history","every_version":true,"find":"major adverse cardiovascular","section_limit":30}}`

Reply: `{"status":"usage","error":{"option":"section","valid_values":["section","--find","--label-section"],"code":"usage.arguments","message":"next reads the current label. To find when text first appeared, use label-history with --label-section and --find."},"next":[{"name":"drug","arguments":{"action":"get","get":{"find":["major adverse cardiovascular"],"id":"Opzelura","section":["label"],"source":"openfda-label"}},"kind":"configure","options":{"label_section":"<TEXT>"}}]}`

Why it is a fault: the caller asked for history and gave the text; only `label_section` was missing. The reply never says so, names `section` as the bad option, lists a "valid values" set that mixes a field name with command-line flags, and its `next` switches to the current label, which cannot answer "when did this first appear". When the caller gives less (no text either), the reply is better: `pv-3b` calls 12–13 got "label-history needs --find TEXT and a supported --label-section" and a `next` that stays on label history. Source: `crates/biomcp/src/grammar/conflicts.rs` (function `history`, the fall-through that sets `section` to `label`) and `crates/biomcp-types/src/response/error/messages.rs:92`. The agent recovered in one turn (calls 42–47) by guessing.

Proposed ticket — "Label history with find but no label section keeps the history request". When `section` is `label-history`, `find` is present and `label_section` is absent, the error should say `label_section` is missing and its `next` should be the same label-history call with `label_section` offered as the option to fill (or defaulted to `boxed_warning` as the no-text case does). Fixed when the `pv-2` call above returns a `next` that is a label-history call and the message names `label_section`.

### Fault 2. `fields` is only accepted at the top level, and every model keeps putting it inside the action — AFTER 1.0

Call (`to-3` calls 7–11): `trial {"action":"get","get":{"id":"NCT04657003","section":"flow","fields":["record","data.title","data.milestones"]}}`

Reply (from the client's check of BioMCP's published tool schema): `Validation failed for tool "mcp__biomcp__trial": - get.fields: unknown field`. The same call with `fields` moved outside `get` worked (calls 12–16).

Why it is a fault: this is the third model to lose calls to it. The 12-04 record counts three GLM refusals of the same kind on `pv-2`, and the 12-03 record says Sol and GLM both "recovered from invalid projection requests" on `to-3`. Every other option lives inside the action object; `fields` alone does not, and the rejection gives no hint where it belongs.

Proposed ticket — "Accept `fields` inside the action object". Either accept `fields` in both places or say in the schema description of each action object that `fields` goes beside `action`. Fixed when the `to-3` call above succeeds, or when its error says "put `fields` beside `action`". This is an additive change, so it can follow 1.0.

### Fault 3. Label-history paging: `section_limit` changes the method, is silently capped, and pages are slow — AFTER 1.0

Call (`pv-3b` call 17): `drug {"action":"get","get":{"id":"NDA022363","section":"label-history","source":"drugsfda","label_section":"adverse_reactions","find":"myasthenia gravis","section_limit":30}}`

Reply after 10.0 s: `"status":"partial"`, `"answer":"On this page (versions 1–10 of 12), no matching adverse_reactions text was found."`, `"method":"Read in order: versions 1–10 of 12. 10/12 opened (limit 10)."` A second call (19, the reply's `page` step) found the answer in versions 11–12 (SUPPL 22, 2024-03-14).

Why it is a fault: three things. (a) Without `section_limit` the same kind of request halves the history and usually answers in one call (`pv-2` call 49: "Halved and sampled earlier labels"); adding `section_limit` silently switches to reading oldest-first, so asking for more returned less. (b) The caller asked for 30 and got 10 with no notice beyond "(limit 10)" in the method text. (c) Pages are slow and stop early without saying why: `pv-3b` call 18 took 15.1 s and opened 8 of 12 (one `not-fetched`), `pv-2` call 48 took 14.2 s and opened 9 of 18, `pv-2` call 49 took 14.2 s. The `page` step itself works, and the statuses are honest. A smaller oddity in the same replies: the `next` list offers the current label under `"kind":"disambiguate"` although nothing is ambiguous.

Proposed ticket — "Label history: a section limit should not change the search method or be cut silently". Fixed when the `pv-3b` call above returns the 2024-03-14 match in one call, or the reply carries a notice saying the limit was reduced to 10 and why the page stopped.

### Fault 4. The same drug search answers `partial` under parallel load, with contradictory source rows — AFTER 1.0 (PM should check against ticket 1431's promise)

Call (`ra-3` call 23, one of five sent together): `drug {"action":"search","search":{"query":"Pepaxto","source":"openfda-label"}}`

Reply after 9.3 s: `"status":"partial"`, notice `"one label query, exact names first; name lookup ran out of time; other names from the typed name's own source; 1 past query size"`, and the source list ends `{"source":"mychem","state":"ok"},{"source":"chembl","state":"ok"},{"source":"mychem","state":"skipped","reason":"deadline-exceeded"},{"source":"chembl","state":"skipped","reason":"deadline-exceeded"}`.

Why it is a fault: the identical call on 12-04 (Sol `ra-3` call 23) returned `complete`. The one result row is the same and the status is honest, so no fact was lost, but the reply lists MyChem and ChEMBL as both answered and skipped. In the same run, lookups of brands with no label took 9.6–16.2 s when twelve calls were sent together (`ra-3` calls 12–15), against about 4 s for brands with a label. Ticket 1431 is titled "drug answer same under load"; whether this case falls inside what it promised can only be settled by reading that ticket's acceptance and rerunning the call under load, which I was not allowed to do.

Proposed ticket — "Drug name search under parallel load: one row per source, and the same status as when run alone". Fixed when five parallel `openfda-label` searches for Pepaxto, Exkivity, Truseltiq and Aliqopa return the same status as each run alone and no source appears twice with different states.

### Fault 5. An "absent" reply for a human cancer brand talks about veterinary labels — AFTER 1.0

Call (`ra-3` call 12; same in 13–15): `drug {"action":"get","get":{"id":"Pepaxto","section":"label","label_section":"indications_and_usage"}}`

Reply: `"status":"absent"` (correct) with the notice `"BioMCP has no route for veterinary drug labels. This route reads human drug labels."`

Why it is a fault: Pepaxto, Exkivity, Truseltiq and Aliqopa are human oncology brands whose labels were withdrawn. The notice is noise and suggests the name may be a veterinary product. It predates this candidate (same notice on 12-04, Sol `ra-3` call 17). Source: `crates/biomcp-query/src/route_scope.rs:21`.

Proposed ticket — "Show the veterinary-label notice only when the name is known to be veterinary". Fixed when the call above returns `absent` without that notice.

### Seen and judged not faults — NO ACTION

- Brand names with more than one current label now return `partial` and name the tie: Litfulo and Xeljanz (`pv-2` calls 28–29), Ibrance capsules versus tablets (`tb-2b` call 13). The reply says which label it chose, why, and offers the others. The agent used them correctly. This is the new name rule working.
- `diagnostic {"action":"search","search":{"source":"fda-cdx","drug_application":"NDA212436","limit":50}}` (`tb-2b` call 8) returned `complete` with zero rows: correct, FDA's list names Itovebi, not Ibrance, on the regimen rows; `regimen_partner: palbociclib` (call 15) found both.
- First `fda-cdx` search took 7.6 s (`tb-2b` call 4), later ones 0.3 s: first-read sync.

## 5. Agent or harness mistakes (not BioMCP)

- `pv-2` calls 37–41: omitted `label_section` (BioMCP's reply made recovery harder, fault 1).
- `pv-3b` calls 12–13: asked for label history with no text; the refusal was clear and its `next` worked.
- `to-3` calls 7–11: `fields` in the wrong place (fault 2 is the BioMCP side).
- `to-3` call 5: asked for eight trials' full participant flow at once (45 KB); the Codex harness cut it at about 20 KB ("truncated output"), forcing re-reads. `pv-2` call 6 (22 KB) and `msl-3` call 5 (27 KB) were cut the same way without harm.
- `ra-3`: did not state the count of 14.

## 7. Could not determine

- GTR sync time limit (1429): no eval case uses GTR.
- Whether faults 1, 3 and 4 reproduce through the CLI: that needs the binary, which I may not run.
- Run-to-run noise: one repeat per case. Terra was cheaper and faster than Sol here, but one run each proves nothing about the spread.
- The CLI arm was not run.

