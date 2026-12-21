# 1470 — Full suite passes on Linux: PDF-reading cases

Status: COMPLETE.
Landed: 83cbc812f73f08f6f1629e5148165d40a68339c6

## Outcome

The full suite (`make full-suite`) passes on Linux as it does on the landing gate: every PDF-reading case (FDA documents, drug label history, drug approvals, MCP PDF reads, MCP parity) returns its document text, and the cause of the Linux failure is named and fixed where it lives.

## Why

Backstop #2 on GitHub (run 48673542657, Linux, main at 00b2a8d) failed 56 cases in the `coverage` stage, all reading PDFs: for example `fda-document-text/diagnostic/pdf-scanned-no-text.yaml` reports `/result/document/pages: expected 1, actual <missing>`, and `fda-documents.yaml` reports `/next/0/kind: expected "page", actual "section"`. The landing gate runs these cases on macOS and they pass. The open question is whether PDF reading is broken on Linux (a product bug that would reach Linux users and the hosted service) or only under the coverage-instrumented build (a harness bug). Relay question 997.

## Starts from

- Starts from: the failed log (`gh run view 48673542657 --log-failed`, around the `coverage` stage); `scripts/test_coverage.py`; how BioMCP reads a PDF (a child process? a sandbox? a bundled reader?) and how the coverage build finds or runs it; the case `fda-document-text/recorded-pdfs-read-the-same-in-child`.
- First question, answered with one job on a Linux build host, not under coverage: run the `fda-document-text` cases with the ordinary debug build. If they fail there, it is a Linux product bug; if they pass, it is the coverage harness.

## Keeps

- Keeps: every case's assertions; coverage thresholds; the PDF reader's size and time limits.

## Proof

- Proof: the cause named with file and line; the `fda-document-text` and `drug-label-history` cases passing on Linux in the build the fix concerns; the fast check; and one manual dispatch of the backstop by the PM after landing.

## Notes

- Cause: the coverage build, not Linux. `Child::answer` in `crates/biomcp/src/pdf_child.rs` starts the PDF child with its environment cleared, so a coverage-instrumented child had no `LLVM_PROFILE_FILE` and wrote its profile at exit to `default_*.profraw` in its working directory. That profile is about 4.7 MB. The child's own output cap, `RLIMIT_FSIZE` of `MAX_OUTPUT` (4 MiB + 4096 bytes, set in `limit()`), is smaller, so the kernel killed every child with `SIGXFSZ` after it had answered. The parent saw an unclean exit and refused every read. The landing gate passed because it runs the cases in the ordinary debug build; only the full suite's `coverage` stage runs them instrumented, and it had not run before on any platform.
- Fix: in coverage builds only (`cfg(coverage)`, which cargo-llvm-cov sets), the parent points the child's `LLVM_PROFILE_FILE` at `/dev/null`. The child's caps, the case assertions and the coverage thresholds are unchanged. The child's own counters were never collected, because the cleared environment always kept them out of the profile directory, so the coverage figures do not move. `fda-document-text/recorded-pdfs-read-the-same-in-child` starts the child itself through the test launcher, which passes the profile pattern on; it now sends that child's profile to `/dev/null` too, so a partial profile cannot land in the collection.
- Evidence on Linux: Relay job 343 ran the ordinary debug build, and all 25 `drug-label-history` cases passed. Relay job 346 ran the coverage build. With the fix, all 25 `drug-label-history` cases passed. With main's spawn restored, `label-history-polg` and `pdf-scanned-no-text` failed exactly as in backstop run 48673542657. An instrumented child wrote a 4,728,520-byte profile, more than the 4,198,400-byte cap. In both builds on that overflow host, `fda-document-text` cases failed with `local_error: busy` before any PDF was read; that host's cache noise is recorded in ticket 1456.