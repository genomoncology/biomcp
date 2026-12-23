# Where does a failed command report its error?

**Answer:** In both places. The full error envelope goes to standard output, because agents read `problems` and `next` from it. One plain line goes to standard error, naming the code and the fix, for people and scripts that read only that. `--format md` writes its error view to standard error and nothing to standard output. No failure exits 0.

**Why:** A command-line review asked for errors on standard error only. That would split the command line from MCP and break agents that read [the envelope](what-does-a-command-print.md). The extra line and the exit code give people what the guideline wants without that cost. The PM's ruling, December 2, 2026.
