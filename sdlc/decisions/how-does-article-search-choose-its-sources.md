# How does article search choose its sources?

**Answer:** Plain PubMed search, in PubMed's own relevance order, is the default. Every other source and method is one option or subcommand away, so an agent on a hard question can walk through several strategies.

- LitSense2 finds sentences that resemble the query, and PubTator3 searches normalized genes, diseases and chemicals. They do different jobs from PubMed, not worse ones. Help describes each source's job and known failure modes, and doesn't rank sources.
- Semantic Scholar gives search, short summaries, citations with their context, recommendations and open-access PDF links. It is free, and its optional key only raises the limit.
- A recommended paper may share neither gene nor topic. That is fine: it serves discovery at the edges.

**Why:** Ian, October 24, 2026: PubMed does a good relevance search, and the rest are for finding the needle in the haystack. The test case: for AKT1 E17K, the recent paper (33123537) is on the first default page, and the 2007 discovery paper (17611497) comes first by citations, which that page's `next` names.
