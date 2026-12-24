# Ideas

One line for each thing that is real but can wait, with what would bring it back. Older and longer ones are in [ideas/](ideas/). A set-aside ticket's full text is in Git, at commit ca42e8708.

| Idea | Why it waits | Back when |
| --- | --- | --- |
| Test servers retry interrupted reads (1623; the work, not yet reviewed, is on the branch `ticket/1623-retry-interrupted-reads-in-test-servers-so-emulated-amd64-runs-pass`) | Nine checks fail only when the Linux amd64 build runs under emulation. The release also runs them on a real amd64 machine, where they pass | One of them fails on a real machine |
| A first gene lookup gets more time to download the gene list (1628) | One of four lookups timed out in a local build. Fourteen fresh lookups on the released 1.0.0 all worked | Anyone reports a first lookup timing out |
| A plain message, and a working `store clean`, when a newer BioMCP wrote the cache (1640) | No released version can cause it yet. 1654 keeps 1.0.x from causing it | A release needs a new cache or query version |
| A long-running server's memory levels off (1648) | On the hosted service it rose to 16% with use, then stayed between 14.6% and 14.8% overnight, with little traffic. An alarm watches memory and fires at 80% | Memory passes 50%, or keeps rising for a day |
| Someone hears when the nightly check can't settle a question | The check passes without saying so. In the last two full runs the same two groups were unsettled: `variant.clinvar.braf`, because both replies are partial, and `disease.validity`, where GenCC took over 8 seconds on December 24, 2026. The replies said so, and neither was wrong | 1.0.2 is out |
| The article text tests pass on a slow disk | Our own tests. On December 24, 2026, with the disk slowed on purpose, main failed 25 of 40 runs of the `article_rights` tests because replies overran the tests' own time limits. With a normal disk, none of 120 runs failed | They fail in a gate again |
| The label history case passes on a busy machine (1649) | Our own test, failed once under load | It fails again |
| Two more tests wait for an event, not for a number of seconds: `fda-document-text/diagnostic/pma-summary-find.yaml` (cause not yet found) and `papers_past_the_lookup_cap_say_they_went_unchecked` (most likely the lookup's 3-second budget again) | Our own tests. Each failed once on a crowded machine on December 22, 2026. A third, `drug-purple-book/every-shipped-name`, failed again and is fixed in 1663. No test is skipped or loosened | Someone next works in that code, or one fails again |
| Name decisions by their question and stop citing closed tickets (1650) | Housekeeping | Someone is sent to a page that is gone |
| UniProt's synonyms answer before a gene name's leading "c" is dropped (1651) | No wrong answer has been seen | A name gives the wrong gene, or 1.1 removes the rule |
| The landing gate refuses a source file over 600 lines again (1652) | A check on our own code | 1.1 starts. Ian wants no giant files, so it comes first there |
| A cell line search leads to the line you named: HeLa itself is 198th of 2,355 matches (1639; built, not reviewed, on the branch `ticket/1639-cell-line-search-leads-to-the-line-you-named`) | No one outside the team has reported it, and `--exclude-derived` already finds the line. Ian paused it on December 23, 2026 | Someone outside reports it |
| The install page leads on to "Connect an agent" | One newcomer, on December 22, 2026, was sent to a first search or Claude Desktop and found the page in the side menu | A second person misses it, or the install page changes for 1632 |
