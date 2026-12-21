# 1464 — Agent rules ask for about three jobs per ticket

Status: COMPLETE.
Landed: 56487461696ea3e67dded9d121957a0f7cfe216c

## Outcome

`AGENTS.md` tells agents to run about three jobs per ticket (the targeted test red, then green with every focused target in one job, then `relay ticket check` once on the final tip) and leaves the landing gate to the lander, instead of asking every agent to run `make landing-gate` before landing.

## Why

Ian, 2026-12-10, through Jarvis: "how do we stop this from ever happening again?" BioMCP ran about 24 machine jobs per landed ticket on 2026-12-10 against a target under 8 (`repos/agents/skills/developer.md`, `reviewer.md`, `throughput.md`). `AGENTS.md` line 5 still says to run `make landing-gate` before landing code changes.

## Keeps

- Keeps: every other rule in `AGENTS.md`; the landing gate run by `relay ticket land`.

## Proof

- Proof: the docs check, inside the landing batch's gate.