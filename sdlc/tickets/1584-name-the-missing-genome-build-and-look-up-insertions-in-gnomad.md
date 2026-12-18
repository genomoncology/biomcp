# 1584 — Name the missing genome build and look up insertions in gnomAD

Status: COMPLETE.
Landed: 191d68ee130ca10a7dc9476a1e26c92649588190

## Outcome

A region search without a genome build says to add the build, and a small insertion can be looked up in gnomAD.

## Why

On aa6b60a6f:
- `search variant --region chr12:120291758-120291903` fails saying `--gene` is required. Adding `--gene RNU4-2` fails saying `--gene` and `--region` cannot be combined. The real gap is `--build GRCh38`, which then works (353 rows). One question run lost seven calls to this loop.
- `variant population VCV003068742 --detail` (RNU4-2 n.64_65insT, the most common cause of ReNU syndrome) cannot proceed, although the registry gives its GRCh38 position as `CM000674.2:g.120291839_120291840insA`. The registry states an insertion with an empty reference; gnomAD needs the base before it.

## Starts from

- Variant search argument checks in `crates/biomcp-types/src/variant/`, and the registry-to-gnomAD ID step.

## Decisions

- PM decision 2026-12-18: the error names `--build`, lists its values, and puts the corrected command first in `next`. Do not assume a build.
- For insertions and deletions, get the preceding base from a reference source BioMCP already uses and build the gnomAD ID. If none can supply it, say that is why. Never invent a base. Left-align as gnomAD does.

## Proof

- Error cases on the command line and typed MCP; cases for an insertion, a deletion and a substitution, checked against gnomAD.

## Defers

- gnomAD coverage by region.
