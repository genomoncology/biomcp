# What belongs in BioData, and what in BioMCP?

**Answer:** BioData holds content: every record or value that states what a publisher says about a biomedical thing, whole, in checked types. It fetches, caches and ranks nothing, and imports nothing from BioMCP. BioMCP holds wrappers around those values: the request, status, paging, counts it computes and how a name was resolved.

- Each adapter turns a source's reply into BioData values first, and records what it drops. Each source has one public conversion function.
- Each registry keeps its own status words. There is no shared trial status.
- BioMCP serves BioData's own schema documents, never its own copies.
- A reply keeps its field names wherever the wrapper can carry the BioData record as it is.
- No one-off data model lives outside BioData. A test holds the line, and its list of exceptions only shrinks.

A part that another project already builds, such as a full variant notation parser, is raised before anyone builds a copy.

**Why:** Ian, December 3, 2026: "the whole project was based on the idea of we're building everything on biodata. Why wouldn't we build everything on biodata?" And December 9: "Where there's adapters for the APIs, there's a bio data structure that's complete. There's no ancillary one-off data models that are not part of the biodata model ecosystem."
