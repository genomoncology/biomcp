# 1596 — Answer label history when a label leaves out a section

Status: COMPLETE.
Landed: cc2e31ff651591868f69a925522faf584bc07a8d

## Outcome

`label-history --find` gives a definite answer when a label leaves out a section it is allowed to leave out, accepts the sections agents ask for, and calls a complete read complete.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- `get drug BLA761435 label-history --find syringe` says "could not tell: no label version could be read". Six of its seven sections read fine. Only `drug_interactions` is `section-not-bounded`, because the label has no section 7: its contents list goes from 6 to 8. A reviewer saw the same on Jyelei, Opuviz and Winrevair. For Winrevair, `--find anaphylaxis` came back partial, and one section alone gave the exact first date.
- `--label-section warnings_and_cautions,adverse_reactions` is refused by a message that lists both as valid. `dosage_forms_and_strengths` is refused.
- `get drug BLA761377 label-history --find retinopathy --decision-from 2026-12-03` reads the one version in the window and is still `partial`.
- `get drug Altuviiio label-history` is `absent` and points to MyChem. `approvals` on the same drug points to the Purple Book.

## Starts from

- `bounded_omission` in `crates/biomcp-query/src/drug/drugsfda/label_contents.rs`, `omitted_earlier` in `history_settle.rs`, and tickets 1082, 1222, 1357 and 1403.

## Decisions

- PM decision 2026-12-19: a section is absent, not unreadable, when the label's contents list skips its number, both neighbours are found, and its heading appears nowhere in the text. If any of these fails, it stays unreadable.
- When some sections of a version read and others do not, give the answer for those that read and name the rest. Never say no version could be read.
- Accept a list of sections, and add `dosage_forms_and_strengths`.
- A date window the user asked for does not make the reply partial. Say which versions the window left out.
- A biologics-center product points to the Purple Book, as `approvals` does.

## Proof

- Cases for a label with no section 7, an unreadable section, two sections at once, section 3, a date window, and Altuviiio, over the command line and MCP.

## Defers

- Older label formats beyond ticket 1082.
