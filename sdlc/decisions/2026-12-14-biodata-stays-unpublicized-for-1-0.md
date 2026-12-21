# BioData stays unpublicized for BioMCP 1.0

Date: 2026-12-14. Decided by: Ian.

Ian (2026-12-14) decided to keep BioData hidden for now as an unpublicized behind-the-scenes dependency while its future clinical architecture settles, rather than releasing and documenting BioData as a public product alongside BioMCP 1.0.

- BioMCP 1.0 continues to build on the shared record crate pinned at an exact Git commit in `Cargo.toml`/`Cargo.lock`, and does not wait for a public BioData 1.0 tag.
- BioMCP's public website, release notes, roadmap, and public schema and field descriptions no longer advertise BioData as a standalone public product or instruct users to depend on BioData directly.
- This supersedes the 2026-12-13 ordering rule in `sdlc/plan.md` (step 2a) that held BioMCP 1.0 until a public BioData 1.0 release was approved and tagged.
- Licence notices (`release/notices.py`), `crates/biodata-convert-example`, and the checked-in `biodata.*` schema IDs remain intact for now; re-pinning to the renamed dependency commit follows in a separate ticket.
