# 1583 — Open the current label when an older original one exists

Status: WITHDRAWN.

Reason: Already correct: the INFeD label BioMCP opens is the maker's (Allergan); the newer one is Henry Schein's repackaged copy of the same product.

## Outcome

Asking for a drug's label by name opens the current label, not an older one from the original packager.

## Why

On aa6b60a6f, `get drug INFeD label --source openfda-label` opens set 94b01b1e-794b-4bea-8e24-2e54683fc023. The reason line says it won as the only original-packager label of two. The other label under the same name and NDA017441, set 99bf34be-cb8a-46d1-9637-5544dc2da287, is dated 2026-04-15. The question run reports the chosen one as dated 2024-08-02; confirm that date first.

## Starts from

- `crates/biomcp-query/src/drug/label_choice.rs` and the label rule in `release/notes.md`.

## Decisions

- PM decision 2026-12-18: work out from DailyMed which labeler holds the application now. Prefer the application holder's newest label over an older original-packager label for the same application. Keep preferring the holder over repackagers, which was the reason for the rule (ELIQUIS must still read Bristol-Myers Squibb's label).
- If the holder cannot be established and another label for the same application is newer, return `partial` with the newer label's date and read command.

## Keeps

- Results for ELIQUIS, Wegovy, Ozempic, Rybelsus and fluorouracil.

## Proof

- Cases for INFeD and each name in Keeps.

## Defers

- Any other change to the label rule.
