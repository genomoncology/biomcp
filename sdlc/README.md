# sdlc/

The plan, decisions and tickets for BioMCP. Relay holds each ticket's status.

| Path | What it is |
| --- | --- |
| [planning/architecture.md](planning/architecture.md) | The layers, the crates, the adapter shape, the output contract and the dependency direction |
| [planning/rust-standards.md](planning/rust-standards.md) | How Rust is written here, the ratchets and which tool enforces each rule |
| [planning/slices.md](planning/slices.md) | How each vertical slice runs, from investigation to tickets |
| [planning/slices/](planning/slices/) | One design file per slice, written when its investigation lands |
| [plan.md](plan.md) | The milestones, in order, and what each promises |
| [initiatives/](initiatives/) | One page for each goal inside a milestone: what, done when, design and order |
| [decisions/](decisions/) | One question per page, with its answer and why |
| [tickets/](tickets/) | One file for each open ticket. A closed ticket's file is deleted, and Git keeps it |
| [features.md](features.md) | One line for each behavior the outside-in cases check |
| [ideas.md](ideas.md) | Things that can wait, one line each, with what would bring them back. Longer, older ones are in [ideas/](ideas/) |
| [records/](records/) | Dated evidence: reviews, audits and measurements |

Each slice adds its own design file, `planning/slices/<entity>.md`, when its investigation lands.

Records name internal machines by role, such as the build machine or the PM's machine. In evidence paths, `{workspace}` is the workspace root on the named machine, `{home}` its home folder, and `{repo}` this repository's working name, so `data/{repo}-evidence/0640/` is the ticket evidence folder. `scripts/check_docs.py` fails on internal names here as in every public file, except in `data/`, the machine-readable registry `pm disk` reads.
