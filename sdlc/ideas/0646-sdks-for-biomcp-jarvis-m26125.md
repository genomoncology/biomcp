# A Python library for BioMCP, and other SDKs

Status: open.

Kind: idea
When: when Ian asks

## Problem

A Python program can't `import biomcp`, ask a question and get typed results. Ian, December 20, 2026, calls a Python library a longer-term goal. It would live in the `biomcp-python` package and call the engine directly, not through a child process. Typed client libraries in other languages, over the command line and MCP, are the wider idea.

## Open questions

- Who is it for, and what do they do that the command line and MCP don't serve well?
- Which part of BioMCP does it expose first?
- How do Python types stay in step with the published reply schemas?
- Which platforms and Python versions need wheels, and how does that change the release?
- What happens to people still pinned to the 0.7.3 library?
