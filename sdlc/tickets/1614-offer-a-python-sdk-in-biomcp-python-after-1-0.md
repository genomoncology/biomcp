# 1614 — Offer a Python SDK in biomcp-python after 1.0

Status: WITHDRAWN.

Reason: Kept as an idea in sdlc/ideas/0646 until Ian asks

Not for 1.0. Do not start before Ian asks.

## Outcome

A Python program can `import biomcp`, ask BioMCP a question and get typed results, calling the engine directly and not through a child process. It lives in the `biomcp-python` package.

## Why

Ian, 2026-12-20, calls this a longer-term goal. The repository has no Python binding today.

## Open questions

- Who is it for, and what do they do that the command line and MCP do not serve well?
- Which part of BioMCP does it expose first?
- How do Python types stay in step with the published reply schemas?
- Which platforms and Python versions need wheels, and how does that change the release?
- What happens to people still pinned to the 0.7.3 library?
