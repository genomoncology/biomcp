# 1665 — What was asked helps choose the record

Status: OPEN.

Status: OPEN.

Kind: bug.
Milestone: 1.0.2.
Worth: A, because a person who asks for a drug's boxed warning can be shown a different kind of product that has none.
Reported by: our ten questions in ordinary words, asked of the published 1.0.1 on December 23, 2026, and an independent review of the code the same day.
Files: crates/biomcp-query/src/drug/ (resolve/named.rs, label_choice.rs, label_elsewhere.rs), crates/biomcp/src/retired/disease.rs, crates/biomcp-types/src/query/disease/, crates/biomcp-query/src/prepare.rs, crates/biomcp-query/src/disease/orphadata.rs, crates/biomcp-query/src/variant/ (shorthand.rs, sections.rs), the usage-error text for `get cell-line`, tests/cases/, tests/replies/, release/notes.md

## Outcome

What a person asked for helps choose the record, and the reply says first which record it chose and why.

## Cause

BioMCP settles which record or source to read before it looks at the section asked for.

- `get drug minoxidil label --label-section boxed_warning` opens Women's Rogaine, a skin product with no boxed warning. 27 of 288 minoxidil labels have one, all oral tablets. Ketorolac opens eye drops with none, while 116 of 145 labels have one.
- `get disease "cystic fibrosis" prevalence` is refused, because any name is treated as an old 0.9 spelling. By number it is refused again until a source is named, though only one source has prevalence. Then the first read downloads whole Orphanet files and fails as too large.
- `get variant "MEFV M694V"` with a section finds two candidates and reads the section for neither.

## Build in this order, one step at a time

1. **Drug labels first**, because a missing boxed warning could hurt someone. When the label usually opened lacks the section and others have it, read the first one that has it, in the usual order. Say so before the text: how many labels have it, their routes, and that the usual pick, by name and route, does not. The status stays `partial` and the others are listed.
2. **Diseases.** Open a name when it is the label of exactly one MONDO disease and no other disease carries it as a name. Otherwise offer the candidates, each with a command that keeps the section asked for. A section that only one source has uses that source.
3. **Prevalence.** With no stored copy, read Orphanet's address for that one disease, about 15 KB.
4. **Variants.** With two or three candidates, show the asked section for each. With more, list them as now.
5. **Cell lines, the message only.** `get cell-line HeLa` is still refused, but the message is wrong. In the terminal it blames `search cell-line`, a command nobody typed. In JSON it says "value not accepted: give error.option a value valid_values accepts". Both should say that `get cell-line` needs an accession, such as CVCL_0030, and give the search to run: `biomcp search cell-line HeLa`. Check whether other `get` commands blame a search the same way, and fix the shared cause.

## Keeps

- **A question that 1.0.1 answers is still answered the same way.** Only a wrong choice or a refusal changes. When the usual label has the section, that label still opens.
- Nothing is picked silently, and BioMCP [doesn't guess what someone means](../decisions/does-biomcp-guess-meaning-from-text.md). "Lupus" is the name of two MONDO diseases, so it offers both.
- A label opened by set ID, and a disease opened by number, never change to another.

This reverses two earlier limits: 1660 left alone which label a generic name opens, and `sdlc/planning/slices/disease.md` says get never selects by name. Correct that page.

## Proof

- Each case above fails on main and passes here, from replies recorded on the day.
- Clindamycin still opens the capsules, flecainide's reply names the labels that carry the warning, and a name with one label sends the same requests as before.
- `get cell-line HeLa` names the right command in the terminal and in JSON, and the search it gives runs as printed.
- "Lupus" offers two diseases, and each offered command runs as printed.
- State the requests each path sends, before and after. Expect one more for a label or a disease name, two for prevalence, and one or two for each variant candidate.
- Name every existing case that changes, and why. The review expects six cases and one runner test.
- The reviewer asks ten questions the builder has not seen.

## Defers

Which label opens when no section is asked for.
