# Which sources may a hosted server use?

**Answer:** Three levels, and our own hosted service runs only the first, whatever key or header a caller sends.

| Level | What runs |
|---|---|
| `restricted` | Only sources, records and fields whose terms allow commercial use. A key never opens a noncommercial or licensed source. NCI's trial search is open and needs a key |
| `commercial` | The above, plus a noncommercial or licensed source when the caller's own required key licenses it. A key that only raises a limit adds nothing, and AlphaGenome stays off even with a key, because its terms bar every commercial entity |
| `academic` | Every configured source |

A deployment sets the highest level it serves. The local command line keeps every configured source.

At `restricted`:

- A source whose terms say nothing about commercial use stays on.
- Papers stay in the results, and text a paper's license doesn't allow is withheld. That check applies on every route that returns text, whatever the source's label.
- cBioPortal studies whose own text limits their purpose are left out.

**Why:** Ian, November 4, 2026: "if it's not safe for commercial use, then I'm not using it in the hosted solution ... Restricted mode means even if you give me the keys, it doesn't use those commercial entities." On silent terms, November 6: "You can keep on things that have no explicit non-commercial use stuff." On papers: "We can still give the maximum return of papers to look at, but maybe that doesn't have the text." On the studies, choosing to leave out all ten: "A is fine thanks".
