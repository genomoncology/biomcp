# 1484 — ClinGen report links pass one URL check in every build

Status: COMPLETE.
Landed: 78e1ba60e7be7e37941e6d0b3390c56d9d65b0f7

## Outcome

ClinGen report links pass through one URL check whether or not the fetch layer is built, so the conversion and the live adapter can never accept different links.

## Why

The reviewer of 1452 found that without the fetch layer, ClinGen's report links go through a hand-written second copy of the URL check, which can drift from the main check.

## Starts from

The ClinGen conversion added in 1452 and the URL check it copies. Move the check to a crate both builds share (as 1452 did for the table reader in biomcp-decode), and delete the copy.

## Keeps

The accepted and refused link forms stay exactly as the main check has them.

## Proof

One check function used by both builds; the existing ClinGen conversion and adapter tests pass; a test that the conversion refuses a link the main check refuses.

## Report

- The link check moved from the fetch crate (`check_annotation_url`) to `biomcp_decode::link::check`, with the same body: the WHATWG URL parser must read the link, its scheme must be `http` or `https`, and it must have a host; fragments and IP hosts stay valid. The fetch crate's copy and its export are deleted.
- `Problems::url` in the adapters is now one function for both builds and calls the shared check. The hand-written form check used without the fetch layer is deleted. It had drifted: it accepted links the main check refuses (a port past 65535, a host the parser refuses) and refused links the main check accepts (an upper-case scheme).
- `biomcp-decode` gains `url` and the exact `idna_adapter` pin the fetch crate uses, so both builds read links with the same parser and the same ASCII-only IDNA backend; the dependency ratchet's layer for `biomcp-decode` lists them.
- The source declarations test calls the shared check in place of the deleted fetch export.
- New test `clingen_report_links_pass_the_shared_url_check` (example program, no fetch layer): a validity row whose report link has port 99999 keeps its record without the link, and a row whose link has an upper-case scheme keeps the link in ClinGen's spelling. Before this change the no-fetch build accepted the first link, so the test fails there by reading; no red job was run.
