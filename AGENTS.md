# BioMCP development

Read `README.md` for current behavior and `sdlc/plan.md` for the release plan.

Keep credentials out of Git. Respect source redistribution terms. Run about three jobs per ticket through `relay-job`: the targeted test red, then green with every focused target (including `make docs-check` for documentation and release metadata changes) in one combined job, then `relay ticket check` once on the final pushed tip; run more only for a question you name. `relay ticket land` runs `make landing-gate`; never run it yourself.
