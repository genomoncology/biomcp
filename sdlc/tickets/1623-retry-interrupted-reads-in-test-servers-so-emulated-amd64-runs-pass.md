# 1623 — Retry interrupted reads in test servers so emulated amd64 runs pass

Status: WITHDRAWN.

Reason: Set aside in [ideas](../ideas.md), December 22, 2026: fails only under emulation; back if one fails on a real machine.
Kind: bug.
Milestone: 1.0.1.
Found in: 1.0.0 (release commit 038d01be1). Ian chose to release 1.0 with it as a known bug (December 21, 2026).
Files: crates/biomcp-test-support/src/lib.rs, crates/biomcp-test-support/src/network_stub.rs, crates/biomcp-test-support/src/socket.rs, crates/biomcp-adapters/tests/alphagenome_registration.rs, crates/biomcp-fetch/tests/double_gzip.rs, crates/biomcp-fetch/tests/support/cache_process.rs, crates/biomcp-fetch/tests/support/mod.rs, crates/biomcp-fetch/tests/transport.rs, crates/biomcp/src/mcp/framing.rs, crates/biomcp/src/mcp/http/wire.rs, crates/biomcp/src/mcp/worker_tests.rs, crates/biomcp/tests/runner/call_queue.rs, crates/biomcp/tests/runner/held_proxy.rs, crates/biomcp/tests/runner/hgnc_sync.rs, crates/biomcp/tests/runner/hosted_cancel.rs, crates/biomcp/tests/runner/http_limits.rs, crates/biomcp/tests/runner/pdf_hosted.rs, crates/biomcp/tests/runner/socket_read.rs, crates/biomcp/tests/runner/variant/section_deadline/peer.rs

## Outcome

Every installed case passes when the Linux amd64 build runs under emulation, because no test server treats an interrupted read as a failure.

## Evidence

The cold Linux build's emulated amd64 run on the M5 (job m5:3194, release commit 038d01be1) fails the same 9 installed cases every time; the native arm64 run passes all of them:
- diagnostic-cdx/first-read-timeout-names-the-wait
- diagnostic-cdx/fresh-refreshes-or-reports-unrefreshed
- disease-gene-validity/held-mondo-check-keeps-stored-curations
- disease-gene-validity/timed-out-first-read-asks-for-sync
- gene-constraint/timed-out-first-read-asks-for-sync
- disease-orphadata/sync-deadline-retains-completed-download
- disease-orphadata/sync-deadline-refetches-expired-download
- mcp-call-queue/hosted-call-waits-for-held-slot
- mcp-call-queue/plain-http-call-waits-for-held-slot

Each failure is "Interrupted system call (os error 4)" in test code:
- crates/biomcp-test-support/src/network_stub.rs disconnected() and the proxy stub behind orphadata. There BioMCP correctly reported reason "proxy" after the stub failed.
- The call-queue runner in crates/biomcp/tests/runner/call_queue.rs.
- Under emulation, blocking reads with SO_RCVTIMEO return EINTR, and the test code treats that as an error instead of retrying.

## Decisions

- Retry on ErrorKind::Interrupted everywhere the test support and runners do blocking socket or pipe I/O. Keep the overall deadline.
- Check whether the product itself has any blocking I/O that could surface EINTR. If it does, fix that too and say so.

## Proof

- On the M5: BIOMCP_RELEASE_COLD=1 make release-linux CONTAINER_ARGS="--platform linux/amd64" with the pinned manylinux-x86_64 BUILD_IMAGE, as release/qualification.md describes. All installed cases must pass.
- The normal gate must pass.

Do NOT land before the 1.0 release. Monday's deploy checks that core main has no non-sdlc change after 038d01be1. Push the branch, hand off, and the PM lands it after release.

General rules:
- Run builds only through relay-job on designated build machines. Keep builds off the coordination host and removable storage.
- Imperative commits, no attribution.
