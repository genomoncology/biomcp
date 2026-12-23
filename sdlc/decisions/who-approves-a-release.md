# Who approves a release, and where?

**Answer:** Ian, before it starts. Nobody pushes a release tag, updates the public repository or publishes a package without his explicit yes. The workflow itself has no pause: once the tag is pushed it checks, publishes, installs from every channel and promotes by itself. "Latest" moves only to the newest stable release, after every install passes. There is no deadline.

**Hosting goes first.** Once the candidate has passed its checks and Ian says yes, in one session:

1. Deploy the hosted service and site from the approved candidate.
2. Check that biomcp.org serves the candidate's installer, with `release/check_installer.py`.
3. Push the tag, on the [merge that joins public history](2026-10-27-append-history-to-biomcp.md). Its workflow publishes.
4. Publish the site pages that describe the new version.

Private or working branches publish nothing.

**Why:** Ian, November 1, 2026, wanted no approval step inside the workflow. On timing, December 20, 2026: "Software when done." The tag's workflow stops before publishing if biomcp.org serves a different installer, so tagging first can't publish (review finding, December 12, 2026).
