# 1496 — TP53 R213X gives the same variant as R213* every night

Status: COMPLETE.
Landed: 26049032904ecaacc91047019b8918dbdb65253f

## Outcome

`biomcp get variant "TP53 R213X"`, with X for stop as clinicians write it, gives the same answer as `TP53 R213*` and `TP53 p.Arg213Ter`: the one ClinVar variant clinvar:43590. It does so every night, whether or not MyVariant answers in time. `search variant --gene TP53 --protein R213X` either accepts X for stop or refuses it with a message a person can act on. Today the error offers "A validated canonical ProteinQuery string" as the valid value.

## Why

The nightly live check (m5:831, at core main 8b1ff03) failed its same-question sweep on one group, `variant.get.tp53-r213`:
- Every other spelling resolved to CA000301.
- `TP53 R213X` came back unresolved with ten ClinVar RCV and VCV candidates, and MyVariant was marked deadline-exceeded.

The case `tests/cases/same-question/variant-clinvar-names.yaml` records the expected answer: "ClinVar files R213X for TP53 under one variant, clinvar:43590; this answer is that record."

## Starts from

- The nightly log in Relay question 1577.
- The variant name resolution path for gene-plus-protein input, and where X for stop is or isn't read.
- The ClinVar name path, which returned candidates instead of one record.
- The `--protein` parser and its usage error text.

Find out first whether this is a timing flake or a real miss: run the group live a few times in a focused job with `scripts/same_question_sweep.py`.

## Keeps

The other spellings' answers; every deadline and pace; no check, limit or allow list loosened.

## Proof

- The same-question group passes live, repeatedly, in a focused job.
- A replay case for R213X when MyVariant times out, if that path is the cause.
- The `--protein` usage error, or X accepted, with a case.
- The fast check.

## Developer notes

- Cause: a timing miss, not a wrong answer. `TP53 R213X` is not protein notation BioMCP reads, so it goes straight to ClinVar's names, which settle one record, clinvar:43590; BioMCP then looks that record up by its ClinVar ID through MyVariant to read its allele. In the nightly reply MyVariant ran out its 15-second limit on that lookup (the only MyVariant failure among the sweep's 1118 replies), so the lookup fell back to reading the ClinVar record and called it `unresolved`, and the sweep read that as candidates. Live, the group agreed on CA000301 in all four runs (three of the two TP53 R213 groups alone, one of all 33 variant groups at once), and five direct runs of `get variant "TP53 R213X"` each resolved (job 291). The MyVariant query itself answers in about half a second.
- Fix: when ClinVar's names settle one record, that record is the answer whatever the lookup after it does. A lookup left `unresolved` with that record becomes `resolved`; a lookup that fails outright, as when the command's time runs out before the ClinVar record can be read, answers with ClinVar's own row for the name. The failed sources still make the reply `partial`, and its restart step stays. No deadline, pace or check changed.
- `--protein R213X` is still refused: trial registries, and BioMCP's own trial spellings, write X for any change at a codon (G12X), so R213X could mean either. The refusal now names how to write a stop. Its text was the generic description BioData's `text_value!` gives a type with none; `ProteinQuery` now passes its own, and the checked-in schemas and the site's types page carry it. `ArticleInput` still has the generic text (15 schemas); it is outside this ticket.
- Cases: `variant/clinvar-name-myvariant-timeout` (the nightly path: HGNC already stored, MyVariant delayed past its limit, the ClinVar record read) and `variant/clinvar-name-myvariant-timeout-cold` (HGNC's recorded download time leaves no time for the record). `variant/search-stop-gain` gains the `--protein R213X` refusal with its exact valid value.
- Seen on the way: with an empty home, `get variant "TP53 R213X"` took 15.5 to 16.3 s of its 20 s, mostly HGNC's first download. That is within budget and unchanged here.
- Jobs: 291 ran the live group (above) on main. 292 on 87dc499 recorded the ClinVar record reply, showed the nightly-path case red with main's names code, and passed schema regeneration (no drift), the changed-schema release check, the site reference check, the docs check, lint and three live runs of the group; its own case first ran into the cold path and failed as `failed`, which the second commit fixes. 293 on d0f5926: all 127 variant cases and the 6 same-question variant cases, the docs check, lint and the live group pass.
