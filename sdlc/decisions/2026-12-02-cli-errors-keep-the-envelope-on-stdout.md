# CLI errors keep the envelope on stdout and summarize on stderr

Decided 2026-12-02 by the BioMCP PM, from the pre-1.0 CLI guidelines review ([record](../records/2026-12-02-cli-guidelines-review-before-1-0.md)).

- A failed command still prints its error envelope on stdout, as [JSON is the default output](2026-10-23-json-is-the-default-output.md) requires: every command prints the envelope, and the CLI and MCP serialize the same response type. Agents read `problems` and `next` from it.
- A failed command also writes one plain line to stderr, naming the error code and the fix, so that people and scripts that read only stderr or the exit code see the failure.
- `--format md` writes its error view to stderr and prints nothing on stdout.
- Exit codes keep the documented table. No failure exits 0.
- Why: the review asked for errors on stderr only. That would split the CLI from MCP and break agents that parse the envelope, which the JSON decision exists to serve. The stderr line and nonzero exit meet the guideline's purpose without that cost.
