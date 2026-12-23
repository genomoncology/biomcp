# Where are replies and results kept?

**Answer:** In one local SQLite file. The transport owns the raw replies. The query store owns entities, links and result pages. A search's results are stored as a snapshot, so paging is stable and a warm page makes no request.

A stored result counts as the current answer only when it is whole. A partial or stale result may serve its own pages but is never reused for a new search.

Not now: a browsable wiki over the same file, and Postgres, which waits until a shared deployment needs several writers at once.

**Why:** Ian, October 23, 2026, chose SQLite. The rule on whole results came from the November 6, 2026 review: a partial result reused as an answer is a wrong answer.
