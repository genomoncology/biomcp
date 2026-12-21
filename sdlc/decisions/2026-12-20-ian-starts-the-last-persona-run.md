# Ian starts the last persona run before 1.0

Decided 2026-12-20 by Ian, passed on by Jarvis (question 16036).

## Decision

"Another run of personas will be done by us when I say. And then we will look at accuracy and efficiency. And evaluate agents and CLI."

1. Land what 1.0 still needs and pass the release checks.
2. Tell Ian it is ready, and stop.
3. Ian says when the persona run starts. No model runs on it before that.
4. Ian, Jarvis and the PM look at accuracy and efficiency, for agents and for the CLI.
5. Publish only on Ian's go.

## How it is judged

Ian chose this the same day (Jarvis question 16040): "Judge accuracy and efficiency separately. Any wrong fact counts against us, whatever the grade. For efficiency, we look at calls, tokens and time compared with November."

- Every fact an answer states is checked against its source, not only the facts in the answer key. Each wrong one is listed with its cause: BioMCP, the agent or the question.
- The model that checks comes from a different maker than the agent.
- Calls, tokens and time per question are shown beside November's.
- Questions that have driven fixes are reported apart from fresh ones. Nobody fixes BioMCP against the fresh ones before the run.

This replaces the exit rule in [the November 12 decision](2026-11-12-1-0-is-done-when-tools-are-efficient-and-personas-reach-a-minus.md), every persona at A- or better, and the six-case spot check in the release guide.
