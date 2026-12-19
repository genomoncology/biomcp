# 1597 — Show EMA approval flags and find EMA medicines by disease

Status: COMPLETE.
Landed: f67c85753ab8a8175eea9eb13294405cd61098f6

## Outcome

A European Medicines Agency lookup shows whether an approval or opinion is conditional, orphan or priority, finds medicines by disease, and does not wait on another source when the typed name is already in EMA's file.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- `get drug Beqalzi regulatory --source ema` shows a positive opinion and omits that it is for conditional approval, which EMA's own file states. The file also gives orphan medicine, PRIME, disease area and ATC code. Case `sonrotoclax-landscape` needed the conditional flag.
- `search drug 'tenosynovial giant cell' --source ema` returns `complete` with 0 rows. Turalio, Romvimza and Pimjetmi all carry that disease in the same file (case `tgct-us-eu-precedent`).
- Several EMA searches at once come back partial with `deadline-exceeded`. A reviewer traced the wait to the MyChem name lookup, not EMA's file.
- `search drug Beqalzi --source ema` labels the match `generic`. It is the brand.

## Starts from

- `crates/biomcp-adapters/src/ema/map.rs`, the EMA search, and ticket 1436.

## Decisions

- PM decision 2026-12-19: show each flag EMA states, in EMA's meaning. A flag EMA leaves empty is not stated, not "no".
- `--indication` searches EMA's indication and disease area text. A name search that finds nothing offers that search in `next`.
- If the typed name exactly matches a name in EMA's file, answer from the file without waiting for the name lookup. Otherwise keep today's lookup.

## Proof

- Cases for a conditional opinion, an orphan medicine, a refused medicine, a disease search with several hits and with none, five searches at once, and the brand label.

## Defers

- EMA product information and opinion documents, and the European Commission's Union Register.
