# 1353 — disease-validity-descendant-curations

Status: COMPLETE.
Landed: dcdc388c24535d4cea7e4a0feb251753d8f5dd2e

Milestone: 10

## Outcome

`get disease "Fanconi anemia" gene-validity --source clingen` no longer leads an agent to believe ClinGen has curated one gene for Fanconi anemia. When curations exist on descendant diseases, the reply either includes them on request or says how many exist and gives a runnable `next` that returns them. The same holds on the MCP `disease` tool and for GenCC.

## Why

On main c010d5be4 (2026-12-02) the command returns one row, FANCM Refuted, with `status: complete` and only the notice "Coverage excludes curations for descendant diseases". ClinGen curates the Fanconi anemia genes (FANCA and the others) against their complementation-group diseases, so an agent answering "which genes are definitively linked to Fanconi anemia" from this reply gets it wrong. The shipped skill uses this exact command as an example, so agents run it. The `next` offers only `--classification`, `--offset` and `--submitter`.

## Proof

- Proof: first, a witness on c010d5be4 against the saved ClinGen export showing the count of curations on descendant diseases of MONDO:0019391 that the reply omits.
- Proof: an outside-in case for the Fanconi anemia command, CLI and MCP, that shows the descendant curations or their count and a `next` that returns them, and a case for a disease with no descendant curations that is unchanged.
- Proof: focused checks and the changed-case runner through `pm job`.

## Starts from

- Starts from: the disease gene-validity route for ClinGen and GenCC, its help and the skill example.

## Keeps

- Keeps: publisher export order, exact-disease results by default if expansion is opt-in, existing size ceilings.

## Changes

- Changes: the disease gene-validity reply, its help and `next`.
