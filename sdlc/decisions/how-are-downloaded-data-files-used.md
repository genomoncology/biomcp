# How are downloaded data files used?

**Answer:** As a source like any other. A local data file, such as EMA's or WHO's, is queried through the same adapter shape as a remote service. The transport downloads, rechecks and stores it, and `biomcp sync NAME` refreshes one. Each file stays only if real questions need it.

**Why:** Ian, October 23, 2026: a data bundle is a local API. One shape keeps the code small and the replies alike.
