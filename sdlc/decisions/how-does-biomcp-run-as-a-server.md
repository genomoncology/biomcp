# How does BioMCP run as a server?

**Answer:** `biomcp serve` speaks MCP over standard input and output, or over HTTP with `--http`, at `/mcp`, with a `/health` address. `--hosted` marks a server shared by many callers and always means HTTP behind a hosting front end: it refuses to start without `--http`. Company networks can add certificate authorities and proxy settings.

**Why:** Ian, October 24, 2026: people on notebooks, agent frameworks and reverse proxies depend on the HTTP address. On hosted, November 16, 2026: every per-caller control is an HTTP header, so hosted without HTTP would have none of them.
