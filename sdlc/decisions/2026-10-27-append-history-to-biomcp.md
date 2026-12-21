# How does a release reach the public BioMCP repository?

**Answer:** As one merge commit on public main. Its first parent is the last public commit and its second is the approved candidate, and its files equal the candidate exactly. The release tag names that merge, and the workflow refuses any other shape. Nothing is force-pushed, so old tags, stars and releases stay, and `git log` shows both histories. Public main moves only after publishing succeeds, so a failed release leaves it untouched.

**Why:** Ian, October 27, 2026, replacing an earlier plan to swap the history out: the public repository already had releases people use.
