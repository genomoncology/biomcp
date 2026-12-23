# How is BioMCP tested?

**Answer:** From the outside, by one small runner that drives the built program and its MCP tools over recorded replies, with no network. A case is a file with a command, a recording and expected values. The routine suite is small enough to run in minutes.

- Every command, option, section and MCP tool has at least one case that checks answer values, and each command has one refusal. A retired command keeps one refusal case. Each case tells a story, says where it came from, and checks an answer verified against the live source.
- Cases come from published papers and real questions. None names or holds a benchmark set. `--cases DIR` runs private sets from outside the repository.
- Each kind of failure is tested once overall, and once per source for trials, variants, drug labels and articles.
- Real recordings come first and join the nightly live check. Made-up replies are only for failures nobody can trigger on purpose, or for sources whose terms [bar public copies](2026-11-16-review-follow-ups.md).
- A duplicate case goes. A unit test stays only where no command can reach the rule, with its reason written down.
- Coverage is reported. It never drives test growth.

`scripts/reply_diff.py` compares two builds' replies as an optional aid for refactoring. A clean result covers only the runs it captured.

**Why:** Ian, October 23 and 29, 2026. About 2,000 tests held 224 calls to one command while 225 required behaviors had none.
