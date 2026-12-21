# 1425 — docs-launch-fixes

Status: COMPLETE. Landed on main through ticket 1432 at ead6e69f3, per the PM decision of 2026-12-09. Publishing the site stays Ian's decision.

Milestone: 10

## Outcome

The docs site is ready to publish and covers every feature (Ian, 2026-12-08: "We want the website to be fully done. Make sure we do a full review of the documentation: that it's ready to go and that it covers all the features."). Every fix in `sdlc/records/2026-12-08-docs-review-before-launch.md` is done, except the hosting items owned by hosting 0160 and the core re-pin that follows the release. In particular:
- `progressive-disclosure.mdx` no longer claims a source is never chosen by a fallback; it describes the real fallbacks.
- One written rule for `complete`, `partial` (including stale or syncing sources and the `incomplete` list) and `absent`, on the site, matching the code, with the exit-code page corrected.
- Pages that show what changed on main on 2026-12-08: how a drug name is resolved (own name first, salt forms, the shared resolver), antibody records, label replies (partial with other labels, brand prefix and ingredient fallbacks, route); the `get drug` help text no longer says "search order".
- The non-blocking fixes: saved work and its MCP tool, the tool count, the disease default source, `--fields`, FAERS role counting, a runnable example on each source page that lacks one, escaped `<id>` in terminal help, and an `llms-full.txt` size an agent can load.
- Every feature in `sdlc/features.md` has a written or generated example.

## Why

The docs review graded the site B and found six launch blockers.

## Proof

- Proof: `make site-build docs-check` and `make landing-gate`; the coverage table in the review re-run with no feature lacking an example.

## Starts from

- Starts from: the review record's ranked fixes with file and line; the docs line `ticket/1406-how-to-use-the-mcp`.

## Defers

- Defers: re-recording the site's live examples, which happens once on the release commit after the last behaviour tickets (1420, 1421, 1422, 1416, 1417) land, together with any pages those tickets change.
