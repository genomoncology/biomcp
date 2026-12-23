# Where does BioMCP save a file?

**Answer:** Only at the path the caller names, for a PDF, a paper's text or a supplementary file. With no path, nothing is saved.

- The reply gives the full path, size, SHA-256, license and source address.
- BioMCP keeps no download folder and no list of saved files, and its cache never holds them. The caller owns the file.
- It never overwrites a file unless told to.
- A server over HTTP refuses to save, because the file would land on the server, and gives the source address instead.

**Why:** Ian, October 24, 2026. The person who asked for a file should know where it is and be the one who deletes it.
