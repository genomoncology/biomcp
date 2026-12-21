# 1600 — Read vaccine labels from DailyMed when openFDA lacks them

Status: COMPLETE.
Landed: a5670c183604661a1366a6f3a9759a4296fafd1b

## Outcome

An agent can read and search a vaccine's US label, or the label of any product that DailyMed lists and openFDA does not carry.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- `get drug Abrysvo label --find Guillain` returns `partial` with no label text, and its only next step is a Purple Book search, which has no label text either. Shingrix does the same. In case `rsv-maternal-gbs` the MCP-only agent could read neither vaccine label: 58 calls, 431,000 tokens and 1 of 8 facts. Agents with a shell read DailyMed with curl.
- A reviewer found no openFDA label for nine vaccine brands. DailyMed lists Abrysvo as set `be18292e-b1a2-4815-a0ed-003efaa6bea3`, with coded sections.

## Starts from

- `crates/biomcp-adapters/src/dailymed.rs`, `crates/biomcp-query/src/drug/cber.rs`, ticket 1222 and `sdlc/records/2026-11-27-source-reach-census.md`.

## Decisions

- PM decision 2026-12-19: when openFDA has no label for the product and DailyMed lists its set, read that set's label from DailyMed, with the same section names, `--find` and limits. Name DailyMed as the source, with the set ID, version and date.
- Products openFDA carries make no new request.
- Choose only a set DailyMed lists under that brand. When several match, list them and do not pick by guess.
- If DailyMed cannot be read, say openFDA does not carry this label and give the DailyMed link. Do not call it `partial` when nothing was read.

## Proof

- Cases for Abrysvo and Shingrix by name, by set ID and by license number, `--find`, two sections, a kit, DailyMed failing, and an ordinary drug with no new request, over the command line, MCP and hosted mode.

## Defers

- Label history for these products.
