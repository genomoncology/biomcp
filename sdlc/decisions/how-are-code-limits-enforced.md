# How are code limits enforced?

**Answer:** By tools that fail the landing gate, not by reviewers' memory. No adapter file is over 300 lines and no function over 80. Layer order and the single transport are checked the same way. The [Rust standards](../planning/rust-standards.md) list every limit and its check.

No file that isn't a test should be over 600 lines. That check was removed on December 15, 2026, and is coming back. The 17 files over the limit today may only shrink, and one is split when work touches it, not just to pass.

A limit is never raised to fit a change. Split the file instead. A scanner's rule is never widened either: classify the finding, fix it at its source, and say so on its ticket.

**Why:** Ian, October 23, 2026. 0.9 doubled to 303,616 lines in six months, with one file of 10,718 lines and a function limit that flagged nothing.
