# Does BioMCP keep old names and formats working?

**Answer:** Within 1.0, yes. A 1.0.x release doesn't break a command, an option or an output field on purpose. Breaking changes wait for 1.1, and its release notes list each one with what to use instead.

Correcting a wrong answer isn't a break. Neither is adding a command, option or field. Ticket 1654 makes the landing gate check this against 1.0.0.

**JSON is what scripts can rely on.** Markdown is a view for people, so its layout, column names and wording may change in any release (PM decision, December 21, 2026).

Names that 1.0 removed from 0.9 stay removed. A removed spelling may answer with one fixed message naming its replacement. A few 0.9 spellings still work: `--query` and `-q`, `-g`, `-l`, and `--source semanticscholar`.

These stay the same in 1.1 too:

- Source keys keep the environment variable names 0.9 used ([settings and keys](where-do-settings-and-keys-live.md)).
- Schema IDs carry a version, so a reader can refuse one it can't read.
- Files of saved work: any 1.x build reads any 1.x file.

The MCP protocol versions BioMCP answers serve today's clients, and this page doesn't decide them.

**Why:** Ian, December 21, 2026: "we were going to try not to break anything going backwards, but that's what 1.1 will be for. There'll be some breaking changes at that point." This replaces what he said on October 31, before 1.0 was public: "The CLI and MCP for now in BioMCP has no backwards compatibility promises." On key names, October 25: he never asked for a rename, and matching new field names doesn't justify breaking people's settings.
