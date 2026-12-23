# What does a command print?

**Answer:** Compact JSON, in one envelope, for every command. The command line and MCP print the same typed reply, and each reply's schema is generated from the code, checked in and versioned.

- `--format md` prints a view for people, made from the same reply and holding nothing the JSON lacks.
- **Help is the one exception.** From 1.0.1, help is plain text when standard output is a terminal and the caller chose no format. A pipe, a file, `--format json` and MCP still get JSON.
- Nulls, empty lists, sections nobody asked for and repeated commands are left out. A search page with no matches has no `items`, so read `total` first. Page lists get no exception.

**Why:** Ian, October 23, 2026: an agent that chains calls needs exact identifiers, statuses and counts it can read without parsing prose, and size matters more than format. On empty pages, November 15: "Yeah, that's fine." One change that wrote empty lists failed 110 checks, and `total` already answers the question. On help, December 21: "BioMCP help should show it in plain text."
