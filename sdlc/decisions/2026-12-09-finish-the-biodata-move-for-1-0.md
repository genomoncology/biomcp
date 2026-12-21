# Finish the BioData move for 1.0

Date: 2026-12-09. Decided by: the PM, within Ian's 2026-12-03 ruling and his words of today.

Ian, 2026-12-09, listing what 1.0 means: "that bio data has been fully fleshed out, and ... that we have a consistent layering of the software, right? Where there's adapters for the APIs, there's a bio data structure that's complete. There's no ancillary one-off data models that are not part of the biodata model ecosystem."

The [audit](../records/2026-12-09-architecture-and-biodata-audit.md) found 237 content types still declared in core. The tickets after the [2026-12-03 decision](2026-12-03-biomcp-builds-on-biodata-in-1-0.md) followed a weighing that had ruled the full move not blocking; the decision's own first bullet, and Ian's sentence above, describe the whole move. So the whole move is 1.0 work, as [planned](../planning/biodata-move.md).

PM decisions that the family tickets rely on:

1. Content is a type that states what a publisher says about a biomedical thing; a wrapper holds BioData values plus request, status, paging, aggregate or name-resolution fields. A test in core enforces the split and its pending lists only shrink.
2. NCI trial sections take BioData field names, as ticket 1393 promised.
3. BioData's GTR record takes the field names core's reply already shows, once the developer confirms the second consumer does not read the native names; if it does, the PM asks that consumer's owner first.
4. Reply JSON keeps its field names wherever the wrapper can flatten the BioData record. It changes only for adverse-event labels and two MAUDE names, NCI names, and two coordinate shapes. There is no backwards-compatibility duty before 1.0; this only saves re-recording.
5. The shapes of OncoKB and COSMIC replies move to public BioData with synthetic fixtures and no licensed data; core is public and already publishes these shapes.
6. VAERS gets BioData types.
7. The seven adverse-event `_label` fields become typed codes in BioData, as seriousness did.
8. Counts and aggregates BioMCP computes stay wrappers.
9. Each core family ticket adds the public conversion function for each of its sources.
10. Types move as they are. Redesign waits until after 1.0 as BioData ideas.
11. BioData's version becomes 1.1.0 at the commit core pins for the release; a registry release still waits for Ian.
12. Core stops generating its own copies of `biodata.*` schema documents and serves BioData's.
