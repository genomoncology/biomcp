# 1398 — citation-refused-edge-is-not-absent

Status: COMPLETE. Landed in the BioData core batch after j54513 passed.
Landed: a65a19dbfcd01fdef6ffbe494b19dc9820230986

Milestone: 10

## Outcome

`article citation-evidence` writes `not-in-references` (or `no-contexts`) only when every edge identity on the pages read was readable and none matched. When an edge that could be the match was refused as unreadable, the reply says the answer is unresolved for that reason and stays partial; it never writes the definite negative. The same holds across continuations.

## Why

Finding 2 of the [whole-project adversarial review](../records/2026-12-03-adversarial-review-whole-project.md), reproduced on Blue in job j53973 with the `article/evidence/context-member-refused` recording: replacing the matching edge with an unreadable member gave one problem, a `partial` envelope, and still the graph notice `not-in-references`, a false negative. Only a clean removal justifies that notice.

## Proof

- Proof: the three arms of j53973 (intact match with one unreadable fragment, unreadable matching edge, clean removal) as cases in CLI JSON and typed MCP; only the clean removal says `not-in-references`. Add a continuation arm.
- Proof: `make handoff-check` through `pm job` on the handed-off revision.

## Changes

- Changes: the Semantic Scholar evidence graph status and notices, and cases.
