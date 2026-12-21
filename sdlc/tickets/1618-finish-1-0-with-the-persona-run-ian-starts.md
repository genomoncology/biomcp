# 1618 — Finish 1.0 with the persona run Ian starts

Status: COMPLETE.
Landed: 43ea3a377a5c0b2c6f03900de99f429e8feaf0c5

## Outcome

The plan and the release guide say how 1.0 finishes, in Ian's words of 2026-12-20: "Another run of personas will be done by us when I say. And then we will look at accuracy and efficiency. And evaluate agents and CLI."

The order is: pass the release checks, tell Ian it is ready, run the personas when he says, look at accuracy and efficiency with him, then publish only on his go. This replaces the six-case spot check and the A- bar as the exit rule.

## Proof

`python3 scripts/check_docs.py` passes, and `sdlc/plan.md` and `release/qualification.md` name one exit rule.
