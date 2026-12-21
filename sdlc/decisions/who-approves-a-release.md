# Who approves a release, and where?

**Answer:** Ian, before it starts. Nobody pushes a release tag, updates the public repository or publishes a package without his explicit yes. The workflow itself has no pause: once the tag is pushed it checks, publishes, installs from every channel and promotes by itself. "Latest" moves only to the newest stable release, after every install passes. There is no deadline.

Private or working branches publish nothing.

**Why:** Ian, November 1, 2026, wanted no approval step inside the workflow. On timing, December 20, 2026: "Software when done."
