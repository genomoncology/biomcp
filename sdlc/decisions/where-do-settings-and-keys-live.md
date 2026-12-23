# Where do settings and source keys live?

**Answer:** In one file, `$XDG_CONFIG_HOME/biomcp/config.json`, or `~/.config/biomcp/config.json` (`%APPDATA%/biomcp/config.json` on Windows). `--config PATH` names another. A flag beats the file, and the file beats the built-in default. Every setting has a flag of the same name. A missing default file is fine; a missing named file, an unknown setting or a bad value is refused by name.

**Keys.** `biomcp key set SOURCE` asks for the key without showing it, or reads one line from a pipe, and stores it in that file, readable only by its owner. It won't replace a stored key without `--replace`. `key list` never prints a value. A key is never a command argument, and MCP refuses every `key` command, so an agent never handles one.

Environment variables also work, after the file, under the names 0.9 used: `S2_API_KEY`, `ONCOKB_TOKEN`, `NCBI_API_KEY`, `NCI_API_KEY`, `OPENFDA_API_KEY`, `ORCID_ACCESS_TOKEN` and `ALPHAGENOME_API_KEY`. The docs lead with `key set`.

Only the program reads the file or the environment; its libraries are handed typed settings. Tests point `XDG_CONFIG_HOME` at an empty folder.

**Why:** BioMCP 0.9 read the environment in 88 places across 47 files. Ian ruled on keys on October 24 and 25, 2026: these are API keys, not secrets that need encryption, and they must stay out of shell history.
