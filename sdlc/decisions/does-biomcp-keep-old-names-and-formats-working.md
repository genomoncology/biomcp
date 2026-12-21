# Does BioMCP keep old names and formats working?

**Answer:** No. The command line and MCP carry no compatibility code: no readers for old formats, no aliases or flags kept for old names, no fallbacks for old settings. The release notes list every removed or changed command, option, setting and field. A removed spelling may answer with one fixed message naming its replacement.

Three things stay the same on purpose:

- Source keys keep the environment variable names 0.9 used ([settings and keys](where-do-settings-and-keys-live.md)).
- Schema IDs carry a version, so a reader can refuse one it can't read.
- Files of saved work: any 1.x build reads any 1.x file.

The MCP protocol versions BioMCP answers serve today's clients, and this page doesn't decide them. A few old spellings still work in the code: `--query` and `-q`, `-g`, `-l`, and `--source semanticscholar`. New ones aren't added.

**Why:** Ian, October 31, 2026: "I have no interest in backwards compatibility," and later that day, "The CLI and MCP for now in BioMCP has no backwards compatibility promises." On key names, October 25: he never asked for a rename, and matching new field names doesn't justify breaking people's settings.

**Reopen if:** Ian says a public release now carries a promise. His words say "for now", and they came before 1.0 was public.
