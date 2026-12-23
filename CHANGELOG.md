# Changelog

## 1.0.1 (2026-12-23)

This release fixes what new users ran into in 1.0.0. It removes no command, option or JSON field.

### Drug labels

- **A label section name BioMCP doesn't know is no longer reported as missing from the label.** In 1.0.0, `--label-section indications` answered that a label has no indications section. It now reads `indications_and_usage` and says so. A name BioMCP can't place is refused with exit code 2, and `next` lists the label's sections. In a comma-separated list, the known sections still return their text.
- `get drug NAME label` says whether the label it read has a boxed warning section, in the new field `boxed_warning_notice`. If that label has none, or BioMCP can't tell, and there are other labels under the name, it also says that BioMCP did not check them and gives the command that does.

### For people at a terminal

- `biomcp --help` is a short page of plain text. Pipes, files, `--format json` and MCP keep the JSON. An agent that runs commands inside a terminal session adds `--format json`.
- Error lines say what to type, with a real example, and name most of what 1.0 removed.
- With `--format md`, the answer comes first. Search tables have at most eight named columns and list the fields they leave out. Abstracts read as plain words, without the formatting marks 1.0.0 showed. A backslash stays where Markdown would read a character as formatting, as in `HLA-B\*57:01`.
- The installer says when its folder isn't on your `PATH` and prints the line that fixes it for bash, zsh or fish.

### Keys and health

- When NCBI, openFDA, NCI or Semantic Scholar rejects your saved API key, the reply says so and how to check or delete it. NCBI's `reason` is now `rejected` in place of `bad-reply`.
- `biomcp health` says at once that it is checking. A source it had no time to ask is `skipped`, not `failed`, and ClinGen is no longer reported as failed when it works.

### Packages

- The PyPI page says what BioMCP does and how to install it.
- The MCP registry entry also lists the hosted server, https://biomcp.org/mcp.

See the [detailed release notes](release/notes.md).

## 1.0.0 (2026-12-21)

BioMCP 1.0 gives researchers and agents one command grammar for finding biomedical records, reading selected parts of a record, and following the evidence back to its source. It keeps the names `biomcp-cli` and `biomcp` for the package and executable.

### Search, read and page

- Use `search ENTITY` to find records and `get ENTITY ID` to read one. Add section names to request specific data such as a trial's eligibility criteria, a gene's ClinVar counts, or a drug label heading.
- Search returns the source's matches under the stated filters. BioMCP reports which sources answered, which were skipped, and which failed. Follow the returned continuation with its filters intact when a reply offers another page.
- Supported drug searches can include names from the source's drug records. ClinicalTrials.gov variant searches can include other spellings, eligibility text, and, with a gene, codon matches. Use `--exact-term` where supported to keep the query to the supplied wording. Read the source notice to see what was searched.
- Keep searches, record lists and notes with the `saved` commands. Saved searches can report which records changed. Local source bundles are managed with `sync`, and `--offline` uses eligible local data and cached replies.

### What you can read

- **Trials.** Read registry results, participant flow, baseline characteristics, and site-level recruitment status. ClinicalTrials.gov documents can be read by physical PDF page or searched for a phrase.
- **Genes and variants.** Resolve gene names through HGNC. Read ClinGen dosage and validity evidence, ClinVar assertions, and gnomAD allele counts with the named dataset and assembly. Separate normalization services retain their own answers.
- **Drugs and safety.** Read FDA applications, label headings and excerpts, market entries, and DDInter interaction pairs. Drugs@FDA generic-name lookups can find applications filed under a salt or ester and explain the match. Label excerpt continuations preserve the selected section and text. FAERS searches explain the names and report scope they counted. A suspect-drug query that exceeds the supported candidate cap reports that limit instead of presenting it as an empty result.
- **Diagnostics and literature.** Search FDA clearance and companion diagnostic records and NCBI's Genetic Testing Registry. Article commands separate full text, supplements, citations, references, and PDF saves. The publisher's access and reuse terms still apply.

### CLI, MCP and migration

- JSON is now the CLI default. Use `--format md` for Markdown. Update scripts to read the advertised schema, reply status, source outcomes and result. Copy command arrays as separate arguments.
- A plain `biomcp serve` lists two tools: `search_tools` finds a tool and loads its inputs, and `call_tool` runs it. Use `--catalog full` to list every typed tool, or `--tool-mode single` to keep the `biomcp` tool with `search` and `fetch`. Run `biomcp mcp-config` to regenerate client configuration. Use `biomcp serve --http [ADDR]` for HTTP MCP.
- Replace the old batch wrappers with `get ENTITY` and several IDs. Replace `--no-cache` with `--fresh`, bundle-first synchronization with `sync SOURCE`, and cache cleaning with `store clean`.
- Global discovery, charts, local study analytics and self-update commands were removed. Use your package manager for updates.

See the [0.9 to 1.0 command map](docs/upgrade.md#commands), [configuration guide](docs/configuration.md), and [detailed release notes](release/notes.md).
