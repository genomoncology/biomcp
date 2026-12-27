# Cautions that apply across sources

These cautions apply to every source or to many of them. A caution that belongs to one source is on that source's page under [data sources](https://biomcp.org/sources/), in its Cautions section. Terms such as [bundle](https://biomcp.org/concepts/glossary/#bundle), [store](https://biomcp.org/concepts/glossary/#store), [pool](https://biomcp.org/concepts/glossary/#pool) and [native](https://biomcp.org/concepts/glossary/#native) are defined in the [glossary](https://biomcp.org/concepts/glossary/). For supported arguments, see the [command reference](reference/commands.md).

## Private information in queries

Do not put patient names, identifiers or other private information in query text. BioMCP sends query text to public sources.

## Cache and store storage

Keep the cache and store folders on a local disk or a local Docker named volume. Sharing one cache between several processes through a Docker Desktop host bind mount or a network filesystem is unsupported and can lose cache writes. [SQLite WAL](https://www.sqlite.org/wal.html#overview) needs processes to share memory on the same host and does not support network filesystems. See [cache and store configuration](configuration.md#cache-and-store-folders) for choosing folders and Docker storage.

## Reading PDFs

An `unsupported` result means the reader cannot handle a feature of the PDF within its safety limits. A `damaged` result means the reader found a structural error, such as overlapping objects. In either case, open the publisher’s document directly. An unread PDF cannot establish that a search term is absent.

## Saving files

A command that saves a file with `--save`, such as `article pdf`, needs `--replace` on the command line to overwrite an existing file. An MCP client over standard input can save new files but cannot use `--replace`. An HTTP server refuses every save. A saved file belongs to the caller: BioMCP keeps no download folder and no list of saved files.

## Gene names

BioMCP checks HGNC symbols, previous symbols and aliases first. If HGNC has no entry, BioMCP checks exact gene names in reviewed human UniProt records. For example, CISK names SGK3. CAPC names both SMC4 and LRRC26, so BioMCP offers both candidates. One UniProt record can hold several genes; a name belongs only to the gene that lists it, so H2ABBD names H2AB3, not H2AB2 from the same record.

BioMCP opens a gene by a UniProt name only when that settles it. When UniProt can't be read in full, or gives the name to a gene that HGNC does not list, the reply is partial, says what is missing, offers the genes it could match and chooses none. Only after UniProt's current records show no match can commands such as `get gene` try another spelling, such as MYC for cMYC. With UniProt switched off, that spelling still works, but the reply is partial and says that UniProt's names were not checked. Article and trial searches accept exact synonyms such as HER1 for EGFR without guessing another spelling.

UniProt protein searches include synonyms. Even when TTF1 is the approved symbol you searched for, a row can belong to NKX2-1, which also goes by TTF1. Check the gene names on each protein.

## Partial replies and drug-name lookups

A reply's `status` says how much of the request was answered; [reply envelope values](https://biomcp.org/reference/envelope/) defines each value.

A reply that answered is `partial` when a requested section was `skipped` or `unavailable`: its source was turned off, its key was missing, or BioMCP could not find the ID that links the record to that source. A failed, stale or syncing source also makes it `partial`. A section that does not apply, or an empty answer from a source that answered, can still come with `complete`. The `incomplete` list names each gap's source, its reason or problem code, and where in the reply to look.

A get with several IDs lists the IDs no source found in `absent`. When it read the requested data for the others, it is `complete`. When every ID is missing, it is `absent` and exits 1.

A read of one record that finds nothing is `failed` if a lookup failed, used stale data or was still syncing. A source that was turned off, had no key, or did not cover the request does not by itself turn a miss into a failure. When every source answered `not-found`, the read is `absent` and exits 1.

Searches follow their own rule. When an article search's open-access or licence check fails, the search's own row stays as it was, a source notice names the check, and the reply is `partial` with an `incomplete` entry at the first unchecked row.

Searches widen a drug name by default. Trial and article searches look the name up in the drug sources and, when it names one drug, also search the other names those sources state for it. A source notice, the explanation attached to a source's entry in the reply, lists the names searched and counts any left out. A name that only labels a compound within one paper, such as "compound 20", a code too short to name a drug, such as "J1" (under three letters and digits, one of them a digit), a name that is one common English word, such as ChEMBL's trade name "Choice" for warfarin, or a name of two to four letters not measured mostly naming the drug where it is sent, such as "ABC" for abacavir or the brand "Soma" for carisoprodol, is never added, because sources match it in unrelated records; the notice names it with its reason. Such names are measured in PubMed, and drug source and FAERS searches take openFDA's measurement where one exists: "KCl" is searched for potassium chloride in openFDA, where every recall holding it is a potassium chloride product, and left out of PubMed, where most articles holding it name something else. A name that fits several drugs is searched as typed, and the reply is `partial` and says so. When the lookup cannot finish, the search runs on the names it has and the reply is `partial` with the reason, such as "name lookup ran out of time"; records filed under other names may be missing. A search widened by drug names is also `partial` when the name source was turned off or skipped. Add `--exact-term` to search only the typed name. The source still decides matching and ranking.

Each added name is searched as one literal phrase, never as its separate words. PubMed drops the quotes from a phrase missing from its phrase index and maps the words one by one, so "AP-32788 SUCCINATE", one of ChEMBL's names for Exkivity, would search for succinate; BioMCP sends each name tagged `[All Fields]`, which keeps it a phrase. Semantic Scholar and LitSense take no phrases, so they get a salt form's molecule, such as AP-32788, in its place. When the lookup runs out of time and the names come from a salt's own record, such as ChEMBL's mobocertinib succinate for Exkivity, the search also takes the molecule's names without the salt word, as the finished lookup does.

FAERS, Drugs@FDA, FDA drug recall, openFDA label and EMA searches widen a drug name the same way; each source's page says how. In each of them, a brand whose names include a salt form, such as Gleevec (imatinib mesylate), also searches the molecule's own name, so the brand and its generic find the same records; a mineral salt such as potassium chloride is never cut down to its ion. MAUDE and VAERS searches take the text as typed.

When a name lookup finds nothing in the source you chose, BioMCP may read the names that MyChem, openFDA labels or ChEMBL state for that drug and search again with one of them. It does so only when exactly one drug matches; an ambiguous name returns a search to run instead. The reply names the source of the name and the spelling that found results, and page commands keep that spelling. A record in another source does not show that the drug is in the source you chose. Turned-off sources and the command's time limit apply to these lookups too, and a failed lookup is shown in the reply. When the source does not answer a search under one of those names, for example because the command's time ran out, the reply keeps the source's answer for the typed name, is `partial`, and names the searches that did not finish.

## Local bundles

Some sources read a [bundle](https://biomcp.org/concepts/glossary/#bundle), a copy of the publisher's dataset kept in the store. A live read can download a missing bundle within the command's time limit when it is no larger than `auto_sync_max_bytes` (32 MiB by default). A larger bundle, such as GTR or Orphadata, returns the `sync` command to run instead.

For bundles that an ordinary read never refreshes, such as FDA companion diagnostics and Orphadata, a failed first download adds a source notice with the cause, the size when known, and how long BioMCP waits before trying again on its own. If the bundle is over the size limit, the reply offers the `sync` command at once. You can run `sync` at any time.

An ordinary read refreshes only HGNC and ClinGen copies that are past their refresh date. A one-shot command tries the refresh before it answers. A local server returns the old rows at once, marked stale, and refreshes them in the background. On a hosted server, a stored copy past its refresh date can still answer, with its retrieval date and without a stale marker. A `--fresh` read waits for the refresh of an HGNC or ClinGen copy and, except on a hosted server, tries to refresh FDA's companion diagnostics. Every other stored copy changes only when you run `sync` or when a hosted server's [schedule](configuration.md#hosted-servers) refreshes it. `--offline` never downloads. Stale rows stay readable with a stale marker.

## openFDA text filters

openFDA answers HTTP 400 to `! # $ ; ? ^ | ~`, the backtick and every character outside ASCII, even inside a quoted phrase. Every openFDA text filter (Drugs@FDA, labels, drug and device recalls, FAERS, MAUDE, 510(k) and PMA) therefore sends an accented Latin letter as its base letter, so `--applicant Nestlé` searches `NESTLE`; drops a separate combining accent mark, as macOS pastes `ü`, so the word stays whole; and replaces the refused characters and other non-ASCII characters, such as ®, with a space, which splits words as openFDA's own text search does.

A value left with no letter or digit, such as `®` alone, is refused before the request for a device recall name, `--intended-use` and `--classification-name`; an applicant like that matches no sponsor. Inside a group of alternatives, such as a second `--product-code` or `--drug`, only that value matches nothing, and the notice says so.

When a value is sent as other words, the source carries a notice such as `--firm was searched as "Pfizer"`. Adverse event and diagnostic replies also show the whole openFDA query in `source_query`; drug replies do not. Quotes and backslashes stay escaped, so no operator, wildcard or field name in a value reaches openFDA as query syntax.
