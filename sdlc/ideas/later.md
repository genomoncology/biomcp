# Later, unordered

Status: open.

Kind: idea
When: when someone needs it, or Ian asks

- A Postgres store, once a shared deployment needs several writers at once.
- Python and TypeScript bindings for BioData.
- Bounded reading of PDF supplements and appendices, which hold variant evidence that BioMCP can only link to today.
- A sourced lookup from a gene and protein change to its rsID, so an empty LitVar lookup such as CDH1 D882N can reach the rsID's papers.
- A `schema validate` command that checks a JSON document against a published schema, and a list of field paths for each schema. Ian asked that the command line tell an agent what JSON it will emit, show any schema and validate a document against one.
- An agent evaluation on each release, with questions across several entities, so a worse agent result shows before publication. Its paid model calls need Ian's yes.
- Could one call name a tool and run it? On six old questions on December 20, 2026, MCP took 31 calls a question where the command line took 10.
- Should code mode see each tool by name? Agents there look for tools named `article` or `trial`, find only `search_tools` and `call_tool`, and go to the web.
- Sixteen new questions nobody has run would show how 1.0 does on questions that didn't shape it.
- A search for drugs by target gene.
- Gene-set enrichment over a gene list, only if Ian asks: he dropped it on October 25, 2026. A finished build is on branch `ticket/1028-gene-set-enrichment` at `168d20e7d`.
