# BioMCP: where things stand

True on December 21, 2026. Read this first, then [plan.md](plan.md), then [AGENTS.md](../AGENTS.md).

## Now

- **Live:** 0.9.3 is the newest published version. The hosted service at biomcp.org runs a November 16 build.
- **Finished but not published:** 1.0. Nothing is tagged, published or deployed. Ian decides the release, and the release runs from a written page kept with the hosted service.
- **The commit to ship** is the one the hosted service is pinned to. Any commit to this repository after it needs a new pin and new checks, except files under `sdlc/`.
- **Promises:** no dates. The old `biomcp-python` package moves to 1.0 without breaking old clients.

## Release checks on 038d01be1 (December 20–21)

- The commit to ship is 038d01be1. Full tests, exact reply formats, the GitHub backstop, the platform rehearsal and the from-scratch Linux build (arm64 every stage; amd64 installed tests natively) passed.
- Stress failed twice on a busy 4-core build machine, in different places, both at the 11 GB cap: hosted PDF reads ran out of time and said so, then a test's own 15-second limit. No wrong answers. One more stress run, alone on a quiet Linux machine with the same cap, is job 2735; its result says whether the failures were load or BioMCP.
- Ticket 1623 (retry interrupted reads in tests and in MCP stdio and HTTP) is ready and goes in 1.0.1, after the release.

## What the last test showed

Six old questions, once each in four setups, on December 20: all 24 answers were right, and a check of 710 stated facts found none wrong and 3 it could not confirm. These questions are how we found the faults, so they show that the fixes hold. They do not show how 1.0 does on new questions. Sixteen new questions exist that nobody has run.

| Setup | Right on December 18 | Right now | Calls per question now | Tokens per question now |
| --- | --- | --- | --- | --- |
| Command line | 6 of 6 | 6 of 6 | 10 | 133,000 |
| Command line with code mode | 5 of 6 | 6 of 6 | 11 | 130,000 |
| MCP only | 2 of 6 | 6 of 6 | 31 | 259,000 |

A fourth setup, MCP from code mode, is left out. Its agent got data from BioMCP in only 1 of 6 runs and downloaded the rest itself.

## Must never happen

- A push, tag, publication or deploy without Ian's word.
- A package version reused. PyPI versions cannot be replaced.
- A BioMCP notice that says more than the source does. On December 20 a note explaining FDA's document dates called a 1900 placeholder a filing date. It was caught in the last review.
- A source's failure shown as "nothing found".

## Known gaps

- Memory (gator:2746, December 21, release commit): a command-line call peaks at 40 to 250 MB; one MCP server process reached 512 MB over three rounds of 40 calls (+53 MB, then +19 MB, all on the metformin label call) and doesn't hand memory back after heavy calls. Not a release problem; a long soak run belongs in 1.0.1. The stress run's 11 GB was the build, file cache and parallel tests.

- ChatGPT and Gemini have not been tried with BioMCP. Claude has been tried only with the November build of the hosted service.
- An app may have to sign in again when its login expires. In a November test the sign-in provider sent no renewal token.
- Drug names ship with today's handling. Ticket 1608 is paused until after 1.0.
- A user's first lookup in a large source can be slow while it downloads. The NCBI Genetic Testing Registry needs `biomcp sync gtr` first.

- One test, `drug/label-currency-history`, failed once on a busy machine and passed when run again. BioMCP's label PDF read most likely hit its time limit, so the reply named the later of two approvals and said "on or before". The answer was honest but the test is strict. Find out for sure and make the test hold under load.

## For the next brainstorm

- **MCP only takes 31 calls per question; the command line takes 10.** About one in five of its calls only looks up how to call a tool. Could one call name the tool and run it? Could a reply carry the next tool's options?
- **Why do agents skip BioMCP in code mode?** The agent asks for tools named `article` or `trial`, finds only `search_tools` and `call_tool`, and goes to the web. Should code mode see each tool by name? Should a test count only when BioMCP was used?
- **Drug names.** One answer for what counts as the same drug across brands, salts, combinations and countries, so that each source stops deciding for itself.
- Run the sixteen new questions, with and without BioMCP, to learn how 1.0 does on questions that did not shape it.
