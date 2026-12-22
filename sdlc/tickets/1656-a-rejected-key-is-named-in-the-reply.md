# 1656 — A rejected key is named in the reply

Status: OPEN.
Kind: bug.
Milestone: 1.0.1.
Worth: B, because a person who mistypes a key or lets it expire loses all of PubMed, and neither they nor their AI app is told why.
Reported by: the maintainer's own test on the live site, December 22, 2026. A dummy NCBI key was saved on the account page, and every PubMed question then failed without a word about the key.
Found in: 1.0.0.
Files: crates/biomcp-adapters/src/key_check.rs, crates/biomcp-adapters/src/guidance.rs, crates/biomcp-query/src/status.rs, crates/biomcp-query/src/health.rs, crates/biomcp/src/mcp/hosted.rs, crates/biomcp/tests/runner/key_check.rs, release/notes.md

## Outcome

When a publisher rejects the person's key, the reply says that the saved key was rejected, names whose key it is, and says to check or delete it.

## Evidence

Released 1.0.0, December 22, 2026, with made-up keys of a realistic length:

| Key | Command | The publisher says | BioMCP says |
| --- | --- | --- | --- |
| NCBI | `search article KRAS --limit 1` | HTTP 400, `API key invalid` | `bad-reply` |
| openFDA | `get drug imatinib label` | HTTP 403, `API_KEY_INVALID` | `rejected` |
| NCI | `search trial --condition C3224 --source nci --limit 1` | HTTP 401, `Forbidden` | `rejected` |

No reply mentions a key. The same PubMed search without a key works.

## Cause

NCBI repeats the key in its error. `contain_response` in `crates/biomcp-fetch/src/containment.rs` rightly blocks any reply that holds the key, so the reason becomes `bad-reply`. For the other two the status is known, but `notices` in `crates/biomcp-adapters/src/guidance.rs` is given only the reason.

`biomcp key check` already tells these cases apart in `crates/biomcp-adapters/src/key_check.rs`.

## Decisions

- PM decision 2026-12-22: move the test for a rejected key into one function that `key check` and ordinary replies both use. Don't write it twice.
- Add a notice to the source's entry. Hosted, it points to the account settings. Locally, it names `biomcp key check` and `biomcp key remove`.
- Say it only when a key was sent. A refusal without a key keeps today's reply.
- For NCBI, the reason becomes `rejected`, which is what happened. Add no new reason.
- Cover NCBI, openFDA and NCI. Cover another keyed source only if the same function already does.

## Keeps

- The key never appears in a reply or a log. The guard in `containment.rs` stays as it is.
- An NCBI reply that fails for any other cause is still `bad-reply`.
- A saved older answer is still used where it is today.

## Proof

- A replay of each publisher's refusal gives the notice, for a local and a hosted call. Each lacks it today.
- The same refusal with no key set gives no notice.
- No reply in these cases contains the key.
- One live PubMed search with a made-up key shows the notice.
