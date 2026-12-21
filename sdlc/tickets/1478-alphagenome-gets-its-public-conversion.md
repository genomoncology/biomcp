# 1478 — AlphaGenome gets its public conversion

Status: COMPLETE.
Landed: c97b8642929b97bc1ab42e01dedf0bf1072b06dd

## Outcome

AlphaGenome has a public conversion function that takes the scoring request BioMCP sent and the streamed reply, and returns BioData's `AlphaGenomeValue` records with their `AlphaGenomeTrack` and `AlphaGenomeGene` metadata, without the fetch layer, with an arm in `biodata-convert-example` and a test against a synthetic stream.

## Why

Ticket 1459's review asked for it: the reply can only be decoded against its request (the scorer order and the requested variant), so the conversion takes both. Ticket 1452 was widened to take it and left it here, because it needs more than a module split.

## Starts from

- The gRPC message framing, the bounded zstd decompression (`grpc::decompress`), the `StreamDecoder` trait, `Limits` and `CodecError` live in the fetch crate, so `ScoreEnvelope` and `TensorStream` build only with fetch. Those pure decoding parts move to `biomcp-decode` (adding `zstd` to its allowed dependencies in the dependency ratchet), leaving connection and persistence in the fetch crate.
- The values are built from a `ScoreReply` in `biomcp-query` (`variant/alphagenome_page.rs`); that mapping moves to the adapters so the conversion and the live path share it.
- AlphaGenome replies are licensed and none is saved in the repository, so the test builds a synthetic stream from the provider's message types.

## Keeps

- Reply JSON; the scoring request bytes; every bound and deadline; builds with and without the fetch feature.

## Proof

- The conversion with its example arm and a synthetic-stream test; the no-fetch build and lint; the conversion example tests; the fast check; the docs check.

## Report

Done:

- `biomcp_adapters::alphagenome::to_values(request, reply)` takes the serialized `ScoreVariantRequest` BioMCP sent and the gRPC response body (each message behind gRPC's zero flag byte and four-byte length) and returns one list of BioData `AlphaGenomeValue` records per requested scorer, in the request's order, each value carrying its `AlphaGenomeTrack` and, for gene rows, its `AlphaGenomeGene`. It rebuilds the request from its variant through the same construction live scoring uses and refuses a request whose bytes differ, so the scorer order the values are read against is the one BioMCP sends. Values whose track or gene metadata was refused, or whose group names another variant, are left out, as BioMCP leaves them out.
- The value mapping moved from `biomcp-query` (`variant/alphagenome_page.rs`) to `alphagenome/score_values.rs` in the adapters (`ScoreGroup::dimensions`, `scalars`, `values`); the live paged section and the conversion share it, so reply JSON is unchanged.
- `Limits`, `CodecError` and the bounded zstd `decompress` moved from the fetch crate's `grpc` module to `biomcp_decode::grpc`, with a new bounded reader of gRPC's message framing (`messages`) held to the same count, message and cumulative framed-byte limits the transport's spool applies. The fetch crate re-exports `Limits` and `CodecError`, so its API and callers are unchanged. `Limits::check` used tokio's semaphore ceiling and tonic's header size; the decode crate names them as `MAX_QUEUED_CALLS` and `FRAME_BYTES`, and the fetch crate asserts at build time that both equal the transport's values, so every bound keeps its value and is still enforced in `Limits::check`. `SCORE_LIMITS`, the default limits and the 120 s deadline are untouched.
- The AlphaGenome module now builds without the fetch feature; the source declaration, endpoint, key check, `score` and `ScoreRequest::human_legacy` (whose error is the fetch crate's `InputError`) stay fetch-only. `StreamDecoder` stays in the fetch crate, since its failure reason is a `biomcp-types` `Reason` the decode crate cannot name; the envelope's two steps became inherent methods that both the fetch-only `StreamDecoder` impl and the conversion call.
- `biodata-convert-example` gains an `alphagenome` arm: FILE is the reply body and the third argument names the request file.
- Test: `alphagenome_scoring_stream_becomes_values_read_against_its_request` in `tests/variant_replies.rs` builds a synthetic exchange field by field from the provider's message types (two gene rows, a NaN gene row, and a zstd-compressed aggregate) and checks values, order, nonfinite naming, a mismatched variant, and refusal of a request BioMCP would not send, a truncated stream, a missing group and a compressed message. No AlphaGenome reply is saved.

Allow-list change: `zstd` added to `biomcp-decode`'s allowed dependencies in the dependency ratchet, as this ticket names; the code moved rather than being added. The fetch crate no longer depends on `zstd`, so it was removed from the fetch crate's manifest and its allow list.

Checks: focused job blue:275 on 8066d3740 passed formatting, `make lint` (with and without the fetch feature, cargo machete, rustdoc), `make ratchets` (59), the adapters' scoring and tensor tests, the five AlphaGenome cases and `scripts/check_docs.py`; its new conversion test failed on a test-side mistake (one protobuf layer too many in the synthetic stream). Job blue:276 on 3c0119dbc ran the conversion example tests, all passing, including the AlphaGenome one.
