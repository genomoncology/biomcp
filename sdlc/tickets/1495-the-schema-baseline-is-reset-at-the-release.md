# 1495 — The schema baseline is reset at the release

Status: COMPLETE.
Landed: e5caff755c24177229dda235a73f617a93bf0823

## Outcome

Plan step Z-3: `release/schema-baseline.json` names the main commit the release is cut from (the tag does not exist yet) and the full schema count, `release/schema-reviews.json` is empty, and `release/qualification.md` has the step. The tag must generate exactly the baseline's schemas: the tag workflow, the landing gate and the full suite compare exactly once the baseline names the Cargo version.

## Why

The schema baseline must describe the release, not an older commit.

## Starts from

The Z-3 section in `sdlc/records/2026-12-12-closing-classification.md`, `scripts/schema_release.py` and `release/qualification.md`. Runs last, after Z-1 and after core pins BioData's closing tag.

## Keeps

Every schema as released.

## Proof

`make schema-release-check` passes with zero reviews; the fast check.

## Report

- The BioData v1.1.1 pin (3f40f24) landed first as 1510, so that the cut could name a main commit that already holds these schemas: the branch's own pin made its schemas differ from main's, and landing squashes. No other core file states the BioData version.
- `scripts/schema_release.py` had no way to cut a baseline ("No baseline update occurs"); every earlier baseline was a hand-made tar and manifest. The PM chose to add one (Relay question 1912), and the 1.0 adversarial review added rules:
  - `make schema-baseline-cut SOURCE_COMMIT=...` (`--cut`) refuses unless the named commit's schema folder holds the working tree's bytes and the schemas pass the comparison with the previous baseline and its reviews. It then writes the archive deterministically, the manifest (Cargo version, `release-candidate`, the full commit, the sha256 and every schema name) and empty reviews.
  - `make schema-release-exact` (`--exact`) fails unless the baseline names the Cargo version and an ancestor of HEAD, `schema-reviews.json` is `{}`, the comparison and drift check pass, and the checked-in schemas equal the baseline archive byte for byte. The tag workflow runs it, with full history for the ancestor check. `make schema-release-check` and the landing gate's `changed-schema-release-check` run it too once the baseline names the Cargo version.
  - The drift test refuses a file in `crates/biomcp-types/schemas/` that no contract writes.
  - `release/qualification.md` gains the cut as a step before selecting main, and its schema row runs the exact check.
- The baseline is 327 schemas from main at `b8391007d4137baf470a93b9e63cbba227cbf748` (1510's landing), the commit this branch last merged, cut from main's previous baseline and reviews; this branch changes no schema. Landing squashes, so a branch commit would never reach main, and the baseline cannot name the 1.0 tag, which does not exist yet. The tag's merge tree equals the approved candidate, so the tag workflow's exact check proves the tagged commit generates exactly these schemas. A schema change after this lands needs a new cut.
