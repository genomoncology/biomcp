# Which sources are on by default?

**Answer:** Every source and field, including those whose terms allow only noncommercial use. A new source follows this rule and needs no licence ruling of its own. [Ian still picks which sources are added](what-comes-in-1-1.md).

- **Each reply names the source and its use label:** `open`, `attribution`, `noncommercial`, `licensed` or `per-record`. The terms and the publisher's page are in `biomcp help sources` and `biomcp health`, not repeated in replies. Orphadata results also carry the statement Orphanet's legal notice asks AI tools to show.
- **Commercial users switch sources off** with `"disable_sources": ["noncommercial", "licensed"]`, or by name. That also drops labeled parts inside a mixed source, such as dbNSFP in MyVariant. A source switched off is reported as skipped and gets no request. The help and docs say so, and `docs/configuration.md` is the one place that states the policy.
- **A source whose terms require the user's own key,** such as OncoKB, NCI or AlphaGenome, runs only with that key. Without it BioMCP sends nothing, not even to public addresses, and the reply says how to add one.
- **A key that only raises a limit is optional.** NCBI, Semantic Scholar and ORCID run without one at their public rate.

Hosted servers follow [their own rule](which-sources-may-the-hosted-service-use.md).

**Why:** Ian, October 24 and 26, 2026: most users are academic researchers, and a commercial user is responsible for knowing each source's terms. He moved the terms out of replies on November 15 ("yes to both"): that saved 7.5% per reply, and only Orphanet's license asks for a statement beside the results.
