# Changelog

## 1.0.2 (2026-12-24)

This release fixes answers that came from the wrong record or gave a number without saying what it counted. It removes no command, option or JSON field.

### Drugs

- **The label section you ask for now helps choose the label.** In 1.0.1, `get drug minoxidil label --label-section boxed_warning` opened a skin product that has no boxed warning, although 27 minoxidil labels have one, all for tablets taken by mouth. It now opens the label of an oral tablet and shows the warning. The reply first says how many labels have the section, and which label the name usually opens. When that usual label has the section, it still opens.
- **A count of side-effect reports says how many use the name you typed.** `search adverse-event Injectafer --exact-term` finds 4,740 reports in FAERS, FDA's database of side-effect reports. In 1,695 of them, only the drug names that FDA adds say Injectafer. The reply now adds "3,045 of 4,740 say this name or a longer name." The total is counted as before.
- **A drug recall search puts the recalls that mention the name you typed first.** `search drug Zantac --source fda-drug-recall` finds 112 recalls, and 12 of them mention Zantac. In 1.0.1 none of the 12 was among the first ten. They now come first, and the reply says how many there are, so a newer recall may follow an older one.

### Diseases, variants and cell lines

- **`get disease` opens a disease by its name in MONDO, the disease list BioMCP uses.** `get disease "cystic fibrosis"`, which 1.0.1 refused, now opens MONDO:0009061 and says so. BioMCP doesn't choose when two diseases share a name, as with lupus, or when the name isn't the disease's main one, as with SLE. It offers each disease with the command that opens it.
- `get disease ID prevalence` works without `--source` and without `sync orphadata` first. Other sections that only one source has (`genes`, `phenotypes`, `incidence` and `survival`) don't need `--source` either.
- When a variant name fits two or three records, as in `get variant "MEFV M694V" clinvar`, each one shows the section you asked for. 1.0.1 listed them without it.
- `search gwas --trait diabetes` names all 18 traits with that word, type 2 diabetes among them. 1.0.1 named only three, and type 2 was not one of them. When more than 25 traits match, the reply names 25 and gives the total.
- `get cell-line HeLa` says that it needs an accession, such as CVCL_0030, and gives the search that finds one. The old message blamed a command you hadn't typed.

### For people at a terminal

- With `--format md`, search tables show what the search matched. A LitSense search shows the sentence it found in each paper. A variant row shows the change in the transcript that matched, not those in other transcripts. Several values in one cell are separated by semicolons, so `Carcinoma, Non-Small-Cell Lung` reads as one condition.
- When a source rejects an API key that came from an environment variable, the reply names the variable. 1.0.1 told you to remove a saved key that didn't exist.

### Hosted servers

- A server that renews its own saved copies (`hosted_bundle_refresh`) no longer runs out of memory on GTR, the genetic test registry, and keeps answering while it renews. In 1.0.1 a server with 1,024 MB was killed. A failed renewal is tried again after an hour, not after a full period. The first renewal starts five minutes after the server does, which `hosted_bundle_start_delay_seconds` changes.

### What is slower or different

- Side-effect and drug recall searches send openFDA one more request. A recall page after the first can need up to three, so it can fail where 1.0.1 needed only one. The error offers the same call again.
- Most disease names that 1.0.1 refused now open a disease or offer some. Check scripts that relied on the refusal.
- A `search gwas --trait` that finds no associations but 11 to 50 matching traits is now `absent` with exit code 1. It was `partial` with exit code 0.
- A `get variant` that names a section and fits two or three records sends more requests, because it reads the section for each. Its status can now be `complete`; in 1.0.1 it was `partial`. BioMCP still doesn't choose, and `resolution` still says `candidates`.
- While a server's renewal or `biomcp sync` puts a large copy in place, a question waits up to about three seconds to save its result, and is then answered without saving. The reply says so, and offers the same search again in place of a link to the next page. In 1.0.1 the question could wait until its time limit.

See the [detailed release notes](release/notes.md).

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
