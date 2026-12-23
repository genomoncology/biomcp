# Which part of the code may depend on which?

**Answer:** Each layer sees only the ones below it.

| Layer | Holds | May not touch |
|---|---|---|
| BioData | Neutral values | Any BioMCP code, or I/O |
| `biomcp-types` | Requests, replies, source names, schemas | |
| `biomcp-fetch` | All network work and the reply cache | |
| Adapters | One source each: its declaration and mapping | The query layer, the program, HTTP clients, SQLite |
| `biomcp-query` | What each entity does, next steps, status, the store | SQLite outside `src/store/` |
| `biomcp` | Grammar, settings, MCP, printing | Adapters; printing reads finished replies only |

`crates/biomcp/tests/ratchets/dependencies.rs` holds the exact allowed list and fails a breach. The [architecture](../planning/architecture.md) describes each layer.

**Why:** In 0.9 every layer reached into every other, and that is why it couldn't be repaired in place. Ian's layered design, October 23, 2026. So 1.0 was a clean start that carried over knowledge, not code.
