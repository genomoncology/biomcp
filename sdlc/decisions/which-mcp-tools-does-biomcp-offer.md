# Which MCP tools does BioMCP offer?

**Answer:** One tool for each thing looked up by name or ID: 13 of them, plus `saved`, `help`, `biomcp`, `search` and `fetch`. The first argument picks the action: search, get, a section or a link to another entity. Each action has typed options. Links between things are views on those things' tools, and helpers such as author or organization are options inside the tool that uses them.

- Every lookup has a tool with typed options. The `biomcp` tool stays for command-line words and upkeep commands.
- Names and descriptions are short. Size is measured but doesn't decide the shape.
- All tools run the same commands as the command line and return the same replies, so the two can't drift. Arguments are a list, never a shell string.
- By default a server lists two small tools: `search_tools` finds a tool and loads its schema, and `call_tool` runs it. `mcp_catalog` lists them all, and `--tool-mode single` offers one `biomcp` tool that takes command-line arguments, with `search` and `fetch` for ChatGPT, which requires those two names.

**Why:** Ian, November 7, 2026: "59 tools just seemed like way too many. 20 to 25 tools feels like the right number of tools, as long as it allows you to get at all the entities ... It can't be hidden." Before this, about 44 commands sat behind one tool with no schema, and agents guessed their arguments.
