# Who approves a larger limit on help or tool text?

**Answer:** Nobody, for one entity's help, a command's or section's steps, or its Markdown: set the limit at the measured size plus 15 percent, rounded up. Record the measurement on the ticket, and the reviewer checks it.

The PM rules when a measurement passes a limit for the whole product (the full command help, the `biomcp` tool's description or the whole tool list), passes a design's allowance by more than half, or needs content removed to fit.

The limits on one typed action:

| Action | Limit | Reason |
|---|---|---|
| Any other action | 2,400 characters | The ordinary limit |
| `search_trial` | 3,500 characters | Its many filters |
| `search_drug` | 3,341 characters | Search by mechanism of action |
| `search_diagnostic` | 2,800 characters | Five FDA and NCBI sources, each with its own filters |
| `get_drug` | 2,900 characters | CIViC's 24 significance values; cutting some would choose which ones agents may use |

A filter that passes one of these needs a new ruling. A 128 KiB limit on the whole tool list guards clients that load every tool.

**Why:** Asking each time slowed work without changing the answer. The PM's rulings, October 26 to November 16, 2026.
