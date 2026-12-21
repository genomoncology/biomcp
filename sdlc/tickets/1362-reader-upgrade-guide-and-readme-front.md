# 1362 — reader-upgrade-guide-and-readme-front

Status: COMPLETE.
Landed: ffc95f359f10e87306678e4dd491a5650f385ae8

Milestone: 10

## Outcome

- A reader-facing upgrade page for 0.9 users lists each changed command as old command, new command and why, with no planning terms such as "parity ledger", "slice" or "ruling". The README, changelog and release notes link to it instead of `sdlc/planning/upgrade.md`.
- The README opens with install, then one example with its output, then a link to biomcp.org. The deep reference paragraphs (keys, proxies, drug-name expansion, bundle sync) move to `docs/configuration.md` or `docs/cautions.md`. Terms such as "source notices", "pool" and "replay" are defined where they first appear, or not used.
- Released material links to its immutable tag. Wheel descriptions and release notes point at the `v1.0.0` tag, not public main or relative paths, and every link resolves in the tag's tree, because packages publish before public main advances.
- The upgrade guide says how to remove a standalone executable installed by the installer, including one at a custom destination. The installer has no uninstall command and gets none.

## Why

The pre-1.0 docs review graded the docs that ship from main D (17 of 30). Pointing 0.9 users at a planning record blocks 1.0, and the README scored 1 of 3 on findability, clarity and one goal per page ([record](../records/2026-12-02-docs-review-before-1-0.md)). The 1.0 adversarial review found that published links point at public main before it holds the 1.0 guide, and that the README sends standalone users to removal steps the installer lacks (finding 11, [record](../records/2026-12-02-adversarial-review-1-0.md)).

## Proof

- Proof: `make docs-check` passes; every README example still replays from its recording.
- Proof: no README, changelog or release-note link points into `sdlc/`.
- Proof: the rendered wheel description and release notes link to the release tag, and each link resolves against the tag's tree.

## Starts from

- Starts from: `README.md`, `CHANGELOG.md`, the release notes, `sdlc/planning/upgrade.md`, `docs/`. For tag links: `README.md:7`, `release/readme.py:7–13`, `release/notes.md:13,17`, `release/workflow.py:146–150`; for removal: `sdlc/planning/upgrade.md:63`, `release/install.sh:6–13,95–108`.

## Keeps

- Keeps: replayed README examples; 0397's Develop paragraph and 0400's proxy sentence facts, which 0401 relies on.

## Defers

- Defers: the docs site refresh, which 0401 owns. Coordinate the upgrade page so the site can serve the same text.

## Changes

- Changes: `README.md`, `CHANGELOG.md`, the release notes, `release/readme.py`, a new `docs/upgrade.md`, and `docs/configuration.md` and `docs/cautions.md`.
